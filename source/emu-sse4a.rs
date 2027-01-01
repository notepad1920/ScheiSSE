use crate::emu_sse42::decode_ea;
use crate::CpuFrame;

#[inline(always)]
fn extrq_bits(low: u64, len: u32, idx: u32) -> u64 {
    if len == 0 {
        low >> idx
    } else if len + idx <= 64 {
        let mask = if len == 64 { !0u64 } else { (1u64 << len) - 1 };
        (low >> idx) & mask
    } else {
        0
    }
}

#[inline(always)]
fn insertq_bits(dst: u64, src: u64, len: u32, idx: u32) -> u64 {
    let bits = if len == 0 { 64 } else { len };
    if bits + idx <= 64 {
        let mask = if bits == 64 { !0u64 } else { (1u64 << bits) - 1 };
        let src_bits = (src & mask) << idx;
        let clr_mask = !(mask << idx);
        (dst & clr_mask) | src_bits
    } else {
        dst
    }
}

pub unsafe fn ud_dispatch_sse4a(
    f: &mut CpuFrame,
    pip: &mut *const u8,
    op1: u8,
    rex: u8,
    has_66: bool,
    has_f2: bool,
    has_f3: bool,
) -> bool {
    let mut ip = *pip;

    if has_66 && op1 == 0x78 && !has_f2 && !has_f3 {
        let modrm = *ip;
        ip = ip.add(1);
        if ((modrm >> 6) & 3) == 3 && ((modrm >> 3) & 7) == 0 {
            let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
            let len = (*ip & 0x3F) as u32;
            ip = ip.add(1);
            let idx = (*ip & 0x3F) as u32;
            ip = ip.add(1);

            f.xmm[rm].u64[0] = extrq_bits(f.xmm[rm].u64[0], len, idx);
            *pip = ip;
            return true;
        }
        return false;
    }

    if has_66 && op1 == 0x79 && !has_f2 && !has_f3 {
        let modrm = *ip;
        ip = ip.add(1);
        if ((modrm >> 6) & 3) == 3 {
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
            let ctrl = f.xmm[rm].u16[0];
            let len = (ctrl & 0x3F) as u32;
            let idx = ((ctrl >> 8) & 0x3F) as u32;

            f.xmm[reg].u64[0] = extrq_bits(f.xmm[reg].u64[0], len, idx);
            *pip = ip;
            return true;
        }
        return false;
    }

    if has_f2 && op1 == 0x78 && !has_66 && !has_f3 {
        let modrm = *ip;
        ip = ip.add(1);
        if ((modrm >> 6) & 3) == 3 {
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
            let len = (*ip & 0x3F) as u32;
            ip = ip.add(1);
            let idx = (*ip & 0x3F) as u32;
            ip = ip.add(1);

            f.xmm[reg].u64[0] = insertq_bits(f.xmm[reg].u64[0], f.xmm[rm].u64[0], len, idx);
            *pip = ip;
            return true;
        }
        return false;
    }

    if has_f2 && op1 == 0x79 && !has_66 && !has_f3 {
        let modrm = *ip;
        ip = ip.add(1);
        if ((modrm >> 6) & 3) == 3 {
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
            let src = f.xmm[rm].u64[0];
            let ctrl = f.xmm[rm].u16[4];
            let len = (ctrl & 0x3F) as u32;
            let idx = ((ctrl >> 8) & 0x3F) as u32;

            f.xmm[reg].u64[0] = insertq_bits(f.xmm[reg].u64[0], src, len, idx);
            *pip = ip;
            return true;
        }
        return false;
    }

    if !has_f2 && !has_f3 && op1 == 0x38 {
        let op2 = *ip;
        ip = ip.add(1);
        if op2 == 0xF0 || op2 == 0xF1 {
            let modrm = *ip;
            ip = ip.add(1);
            if ((modrm >> 6) & 3) != 3 {
                let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
                let w = if (rex & 8) != 0 {
                    3
                } else if has_66 {
                    1
                } else {
                    2
                };
                let addr = decode_ea(&mut ip, f, modrm, rex);
                if op2 == 0xF0 {
                    match w {
                        1 => {
                            let v = (*(addr as usize as *const u16)).swap_bytes();
                            f.gpr[reg] = (f.gpr[reg] & !0xFFFF) | (v as u64);
                        }
                        2 => {
                            let v = (*(addr as usize as *const u32)).swap_bytes();
                            f.gpr[reg] = v as u64;
                        }
                        _ => {
                            f.gpr[reg] = (*(addr as usize as *const u64)).swap_bytes();
                        }
                    }
                } else {
                    match w {
                        1 => *(addr as usize as *mut u16) = (f.gpr[reg] as u16).swap_bytes(),
                        2 => *(addr as usize as *mut u32) = (f.gpr[reg] as u32).swap_bytes(),
                        _ => *(addr as usize as *mut u64) = f.gpr[reg].swap_bytes(),
                    }
                }
                *pip = ip;
                return true;
            }
        }
    }

    false
}
