use crate::emu_sse42::{decode_ea, decode_rm_gpr, decode_rm_xmm};
use crate::{CpuFrame, XmmReg};

#[inline]
unsafe fn decode_rm_xmm_partial(
    pip: &mut *const u8,
    f: &CpuFrame,
    modrm: u8,
    rex: u8,
    byte_len: usize,
) -> XmmReg {
    let mut res = XmmReg::zeroed();
    let mode = (modrm >> 6) & 3;
    if mode == 3 {
        let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
        return f.xmm[rm];
    }
    let addr = decode_ea(pip, f, modrm, rex);
    let p = addr as usize as *const u8;
    for i in 0..byte_len {
        res.u8[i] = *p.add(i);
    }
    res
}

#[inline]
fn round_f32(x: f32, mode: u8) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x >= 8388608.0f32 || x <= -8388608.0f32 {
        return x;
    }
    let i = x as i32;
    let fi = i as f32;
    if fi == x {
        return x;
    }
    match mode & 3 {
        0 => {
            let diff = x - fi;
            if diff > 0.5f32 {
                fi + 1.0f32
            } else if diff < -0.5f32 {
                fi - 1.0f32
            } else if diff == 0.5f32 {
                if (i & 1) != 0 {
                    fi + 1.0f32
                } else {
                    fi
                }
            } else if diff == -0.5f32 {
                if (i & 1) != 0 {
                    fi - 1.0f32
                } else {
                    fi
                }
            } else {
                fi
            }
        }
        1 => {
            if x < fi {
                fi - 1.0f32
            } else {
                fi
            }
        }
        2 => {
            if x > fi {
                fi + 1.0f32
            } else {
                fi
            }
        }
        _ => fi,
    }
}

#[inline]
fn round_f64(x: f64, mode: u8) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x >= 4503599627370496.0f64 || x <= -4503599627370496.0f64 {
        return x;
    }
    let i = x as i64;
    let fi = i as f64;
    if fi == x {
        return x;
    }
    match mode & 3 {
        0 => {
            let diff = x - fi;
            if diff > 0.5f64 {
                fi + 1.0f64
            } else if diff < -0.5f64 {
                fi - 1.0f64
            } else if diff == 0.5f64 {
                if (i & 1) != 0 {
                    fi + 1.0f64
                } else {
                    fi
                }
            } else if diff == -0.5f64 {
                if (i & 1) != 0 {
                    fi - 1.0f64
                } else {
                    fi
                }
            } else {
                fi
            }
        }
        1 => {
            if x < fi {
                fi - 1.0f64
            } else {
                fi
            }
        }
        2 => {
            if x > fi {
                fi + 1.0f64
            } else {
                fi
            }
        }
        _ => fi,
    }
}

pub unsafe fn ud_dispatch_sse41(
    f: &mut CpuFrame,
    pip: &mut *const u8,
    op1: u8,
    rex: u8,
) -> bool {
    let mut ip = *pip;

    if op1 == 0x38 {
        let op2 = *ip;
        ip = ip.add(1);
        let modrm = *ip;
        ip = ip.add(1);
        let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;

        match op2 {
            0x10 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..16 {
                    if (f.xmm[0].u8[i] & 0x80) != 0 {
                        f.xmm[reg].u8[i] = src.u8[i];
                    }
                }
            }
            0x14 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    if (f.xmm[0].u32[i] & 0x8000_0000) != 0 {
                        f.xmm[reg].u32[i] = src.u32[i];
                    }
                }
            }
            0x15 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..2 {
                    if (f.xmm[0].u64[i] & 0x8000_0000_0000_0000) != 0 {
                        f.xmm[reg].u64[i] = src.u64[i];
                    }
                }
            }
            0x17 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let and0 = f.xmm[reg].u64[0] & src.u64[0];
                let and1 = f.xmm[reg].u64[1] & src.u64[1];
                let nand0 = (!f.xmm[reg].u64[0]) & src.u64[0];
                let nand1 = (!f.xmm[reg].u64[1]) & src.u64[1];
                let mut rf = f.rflags & !0x8D5u64;
                if (and0 | and1) == 0 {
                    rf |= 0x40;
                }
                if (nand0 | nand1) == 0 {
                    rf |= 0x01;
                }
                f.rflags = rf;
            }
            0x20 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..8 {
                    f.xmm[reg].i16[i] = src.i8[i] as i16;
                }
            }
            0x21 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 4);
                for i in 0..4 {
                    f.xmm[reg].i32[i] = src.i8[i] as i32;
                }
            }
            0x22 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 2);
                for i in 0..2 {
                    f.xmm[reg].i64[i] = src.i8[i] as i64;
                }
            }
            0x23 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..4 {
                    f.xmm[reg].i32[i] = src.i16[i] as i32;
                }
            }
            0x24 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 4);
                for i in 0..2 {
                    f.xmm[reg].i64[i] = src.i16[i] as i64;
                }
            }
            0x25 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..2 {
                    f.xmm[reg].i64[i] = src.i32[i] as i64;
                }
            }
            0x28 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                f.xmm[reg].i64[0] = (f.xmm[reg].i32[0] as i64) * (src.i32[0] as i64);
                f.xmm[reg].i64[1] = (f.xmm[reg].i32[2] as i64) * (src.i32[2] as i64);
            }
            0x29 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                f.xmm[reg].u64[0] = if f.xmm[reg].u64[0] == src.u64[0] { !0 } else { 0 };
                f.xmm[reg].u64[1] = if f.xmm[reg].u64[1] == src.u64[1] { !0 } else { 0 };
            }
            0x2A => {
                let mode = (modrm >> 6) & 3;
                if mode == 3 {
                    return false;
                }
                f.xmm[reg] = decode_rm_xmm(&mut ip, f, modrm, rex);
            }
            0x2B => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let dst = f.xmm[reg];
                for i in 0..4 {
                    let v0 = dst.i32[i];
                    f.xmm[reg].u16[i] = v0.clamp(0, 0xFFFF) as u16;
                    let v1 = src.i32[i];
                    f.xmm[reg].u16[i + 4] = v1.clamp(0, 0xFFFF) as u16;
                }
            }
            0x30 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..8 {
                    f.xmm[reg].u16[i] = src.u8[i] as u16;
                }
            }
            0x31 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 4);
                for i in 0..4 {
                    f.xmm[reg].u32[i] = src.u8[i] as u32;
                }
            }
            0x32 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 2);
                for i in 0..2 {
                    f.xmm[reg].u64[i] = src.u8[i] as u64;
                }
            }
            0x33 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..4 {
                    f.xmm[reg].u32[i] = src.u16[i] as u32;
                }
            }
            0x34 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 4);
                for i in 0..2 {
                    f.xmm[reg].u64[i] = src.u16[i] as u64;
                }
            }
            0x35 => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                for i in 0..2 {
                    f.xmm[reg].u64[i] = src.u32[i] as u64;
                }
            }
            0x38 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..16 {
                    if src.i8[i] < f.xmm[reg].i8[i] {
                        f.xmm[reg].i8[i] = src.i8[i];
                    }
                }
            }
            0x39 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    if src.i32[i] < f.xmm[reg].i32[i] {
                        f.xmm[reg].i32[i] = src.i32[i];
                    }
                }
            }
            0x3A => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..8 {
                    if src.u16[i] < f.xmm[reg].u16[i] {
                        f.xmm[reg].u16[i] = src.u16[i];
                    }
                }
            }
            0x3B => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    if src.u32[i] < f.xmm[reg].u32[i] {
                        f.xmm[reg].u32[i] = src.u32[i];
                    }
                }
            }
            0x3C => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..16 {
                    if src.i8[i] > f.xmm[reg].i8[i] {
                        f.xmm[reg].i8[i] = src.i8[i];
                    }
                }
            }
            0x3D => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    if src.i32[i] > f.xmm[reg].i32[i] {
                        f.xmm[reg].i32[i] = src.i32[i];
                    }
                }
            }
            0x3E => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..8 {
                    if src.u16[i] > f.xmm[reg].u16[i] {
                        f.xmm[reg].u16[i] = src.u16[i];
                    }
                }
            }
            0x3F => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    if src.u32[i] > f.xmm[reg].u32[i] {
                        f.xmm[reg].u32[i] = src.u32[i];
                    }
                }
            }
            0x40 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                for i in 0..4 {
                    f.xmm[reg].u32[i] = f.xmm[reg].u32[i].wrapping_mul(src.u32[i]);
                }
            }
            0x41 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let mut min_val = src.u16[0];
                let mut min_idx = 0u16;
                for i in 1..8u16 {
                    if src.u16[i as usize] < min_val {
                        min_val = src.u16[i as usize];
                        min_idx = i;
                    }
                }
                f.xmm[reg].u64[0] = 0;
                f.xmm[reg].u64[1] = 0;
                f.xmm[reg].u16[0] = min_val;
                f.xmm[reg].u16[1] = min_idx;
            }
            _ => return false,
        }
        *pip = ip;
        return true;
    }

    if op1 == 0x3A {
        let op2 = *ip;
        ip = ip.add(1);
        let modrm = *ip;
        ip = ip.add(1);
        let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
        let mode = (modrm >> 6) & 3;
        let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;

        match op2 {
            0x08 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                for i in 0..4 {
                    f.xmm[reg].f32[i] = round_f32(src.f32[i], imm8);
                }
            }
            0x09 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                for i in 0..2 {
                    f.xmm[reg].f64[i] = round_f64(src.f64[i], imm8);
                }
            }
            0x0A => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 4);
                let imm8 = *ip;
                ip = ip.add(1);
                f.xmm[reg].f32[0] = round_f32(src.f32[0], imm8);
            }
            0x0B => {
                let src = decode_rm_xmm_partial(&mut ip, f, modrm, rex, 8);
                let imm8 = *ip;
                ip = ip.add(1);
                f.xmm[reg].f64[0] = round_f64(src.f64[0], imm8);
            }
            0x0C => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                for i in 0..4 {
                    if (imm8 & (1 << i)) != 0 {
                        f.xmm[reg].u32[i] = src.u32[i];
                    }
                }
            }
            0x0D => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                for i in 0..2 {
                    if (imm8 & (1 << i)) != 0 {
                        f.xmm[reg].u64[i] = src.u64[i];
                    }
                }
            }
            0x0E => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                for i in 0..8 {
                    if (imm8 & (1 << i)) != 0 {
                        f.xmm[reg].u16[i] = src.u16[i];
                    }
                }
            }
            0x14 => {
                let addr = if mode == 3 {
                    0
                } else {
                    decode_ea(&mut ip, f, modrm, rex)
                };
                let imm8 = *ip;
                ip = ip.add(1);
                let val = f.xmm[reg].u8[(imm8 & 0x0F) as usize];
                if mode == 3 {
                    f.gpr[rm] = val as u64;
                } else {
                    *(addr as usize as *mut u8) = val;
                }
            }
            0x16 => {
                let addr = if mode == 3 {
                    0
                } else {
                    decode_ea(&mut ip, f, modrm, rex)
                };
                let imm8 = *ip;
                ip = ip.add(1);
                if (rex & 8) != 0 {
                    let val = f.xmm[reg].u64[(imm8 & 1) as usize];
                    if mode == 3 {
                        f.gpr[rm] = val;
                    } else {
                        *(addr as usize as *mut u64) = val;
                    }
                } else {
                    let val = f.xmm[reg].u32[(imm8 & 3) as usize];
                    if mode == 3 {
                        f.gpr[rm] = val as u64;
                    } else {
                        *(addr as usize as *mut u32) = val;
                    }
                }
            }
            0x17 => {
                let addr = if mode == 3 {
                    0
                } else {
                    decode_ea(&mut ip, f, modrm, rex)
                };
                let imm8 = *ip;
                ip = ip.add(1);
                let val = f.xmm[reg].u32[(imm8 & 3) as usize];
                if mode == 3 {
                    f.gpr[rm] = val as u64;
                } else {
                    *(addr as usize as *mut u32) = val;
                }
            }
            0x20 => {
                let val = decode_rm_gpr(&mut ip, f, modrm, rex, 0) as u8;
                let imm8 = *ip;
                ip = ip.add(1);
                f.xmm[reg].u8[(imm8 & 0x0F) as usize] = val;
            }
            0x21 => {
                let src_val = if mode == 3 {
                    let count_s = ((*ip >> 6) & 3) as usize;
                    f.xmm[rm].u32[count_s]
                } else {
                    let addr = decode_ea(&mut ip, f, modrm, rex);
                    *(addr as usize as *const u32)
                };
                let imm8 = *ip;
                ip = ip.add(1);
                let count_d = ((imm8 >> 4) & 3) as usize;
                f.xmm[reg].u32[count_d] = src_val;
                for i in 0..4 {
                    if (imm8 & (1 << i)) != 0 {
                        f.xmm[reg].u32[i] = 0;
                    }
                }
            }
            0x22 => {
                if (rex & 8) != 0 {
                    let val = decode_rm_gpr(&mut ip, f, modrm, rex, 3);
                    let imm8 = *ip;
                    ip = ip.add(1);
                    f.xmm[reg].u64[(imm8 & 1) as usize] = val;
                } else {
                    let val = decode_rm_gpr(&mut ip, f, modrm, rex, 2) as u32;
                    let imm8 = *ip;
                    ip = ip.add(1);
                    f.xmm[reg].u32[(imm8 & 3) as usize] = val;
                }
            }
            0x40 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                let mut sum = 0.0f32;
                for i in 0..4 {
                    if (imm8 & (1 << (i + 4))) != 0 {
                        sum += f.xmm[reg].f32[i] * src.f32[i];
                    }
                }
                for i in 0..4 {
                    f.xmm[reg].f32[i] = if (imm8 & (1 << i)) != 0 { sum } else { 0.0f32 };
                }
            }
            0x41 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                let mut sum = 0.0f64;
                for i in 0..2 {
                    if (imm8 & (1 << (i + 4))) != 0 {
                        sum += f.xmm[reg].f64[i] * src.f64[i];
                    }
                }
                for i in 0..2 {
                    f.xmm[reg].f64[i] = if (imm8 & (1 << i)) != 0 { sum } else { 0.0f64 };
                }
            }
            0x42 => {
                let src = decode_rm_xmm(&mut ip, f, modrm, rex);
                let imm8 = *ip;
                ip = ip.add(1);
                let dst = f.xmm[reg];
                let dst_off = if (imm8 & 4) != 0 { 4 } else { 0 };
                let src_off = ((imm8 & 3) * 4) as usize;
                for i in 0..8 {
                    let mut sad = 0u16;
                    for k in 0..4 {
                        let a = dst.u8[dst_off + i + k] as i32;
                        let b = src.u8[src_off + k] as i32;
                        sad += (a - b).unsigned_abs() as u16;
                    }
                    f.xmm[reg].u16[i] = sad;
                }
            }
            _ => return false,
        }
        *pip = ip;
        return true;
    }

    false
}