use crate::emu_sse41::ud_dispatch_sse41;
use crate::{CpuFrame, XmmReg};

static POPCNT_LUT: [u8; 256] = [
    0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5,
    1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6,
    1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6,
    2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7,
    1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6,
    2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7,
    2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7,
    3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 4, 5, 5, 6, 5, 6, 6, 7, 5, 6, 6, 7, 6, 7, 7, 8,
];

static CRC32C_LUT: [u32; 256] = [
    0x00000000, 0xF26B8303, 0xE13B70F7, 0x1350F3F4, 0xC79A971F, 0x35F1141C, 0x26A1E7E8, 0xD4CA64EB,
    0x8AD958CF, 0x78B2DBCC, 0x6BE22838, 0x9989AB3B, 0x4D43CFD0, 0xBF284CD3, 0xAC78BF27, 0x5E133C24,
    0x105EC76F, 0xE235446C, 0xF165B798, 0x030E349B, 0xD7C45070, 0x25AFD373, 0x36FF2087, 0xC494A384,
    0x9A879FA0, 0x68EC1CA3, 0x7BBCEF57, 0x89D76C54, 0x5D1D08BF, 0xAF768BBC, 0xBC267848, 0x4E4DFB4B,
    0x20BD8EDE, 0xD2D60DDD, 0xC186FE29, 0x33ED7D2A, 0xE72719C1, 0x154C9AC2, 0x061C6936, 0xF477EA35,
    0xAA64D611, 0x580F5512, 0x4B5FA6E6, 0xB93425E5, 0x6DFE410E, 0x9F95C20D, 0x8CC531F9, 0x7EAEB2FA,
    0x30E349B1, 0xC288CAB2, 0xD1D83946, 0x23B3BA45, 0xF779DEAE, 0x05125DAD, 0x1642AE59, 0xE4292D5A,
    0xBA3A117E, 0x4851927D, 0x5B016189, 0xA96AE28A, 0x7DA08661, 0x8FCB0562, 0x9C9BF696, 0x6EF07595,
    0x417B1DBC, 0xB3109EBF, 0xA0406D4B, 0x522BEE48, 0x86E18AA3, 0x748A09A0, 0x67DAFA54, 0x95B17957,
    0xCBA24573, 0x39C9C670, 0x2A993584, 0xD8F2B687, 0x0C38D26C, 0xFE53516F, 0xED03A29B, 0x1F682198,
    0x5125DAD3, 0xA34E59D0, 0xB01EAA24, 0x42752927, 0x96BF4DCC, 0x64D4CECF, 0x77843D3B, 0x85EFBE38,
    0xDBFC821C, 0x2997011F, 0x3AC7F2EB, 0xC8AC71E8, 0x1C661503, 0xEE0D9600, 0xFD5D65F4, 0x0F36E6F7,
    0x61C69362, 0x93AD1061, 0x80FDE395, 0x72966096, 0xA65C047D, 0x5437877E, 0x4767748A, 0xB50CF789,
    0xEB1FCBAD, 0x197448AE, 0x0A24BB5A, 0xF84F3859, 0x2C855CB2, 0xDEEEDFB1, 0xCDBE2C45, 0x3FD5AF46,
    0x7198540D, 0x83F3D70E, 0x90A324FA, 0x62C8A7F9, 0xB602C312, 0x44694011, 0x5739B3E5, 0xA55230E6,
    0xFB410CC2, 0x092A8FC1, 0x1A7A7C35, 0xE811FF36, 0x3CDB9BDD, 0xCEB018DE, 0xDDE0EB2A, 0x2F8B6829,
    0x82F63B78, 0x709DB87B, 0x63CD4B8F, 0x91A6C88C, 0x456CAC67, 0xB7072F64, 0xA457DC90, 0x563C5F93,
    0x082F63B7, 0xFA44E0B4, 0xE9141340, 0x1B7F9043, 0xCFB5F4A8, 0x3DDE77AB, 0x2E8E845F, 0xDCE5075C,
    0x92A8FC17, 0x60C37F14, 0x73938CE0, 0x81F80FE3, 0x55326B08, 0xA759E80B, 0xB4091BFF, 0x466298FC,
    0x1871A4D8, 0xEA1A27DB, 0xF94AD42F, 0x0B21572C, 0xDFEB33C7, 0x2D80B0C4, 0x3ED04330, 0xCCBBC033,
    0xA24BB5A6, 0x502036A5, 0x4370C551, 0xB11B4652, 0x65D122B9, 0x97BAA1BA, 0x84EA524E, 0x7681D14D,
    0x2892ED69, 0xDAFA6E6A, 0xC9AA9D9E, 0x3BC11E9D, 0xEF0B7A76, 0x1D60F975, 0x0E300A81, 0xFC5B8982,
    0xB21572C9, 0x407EF1CA, 0x532E023E, 0xA145813D, 0x758FE5D6, 0x87E466D5, 0x94B49521, 0x66DF1622,
    0x38CC2A06, 0xCAA7A905, 0xD9F75AF1, 0x2B9CD9F2, 0xFF56BD19, 0x0D3D3E1A, 0x1E6DCDE6, 0xEC064EE5,
    0xC38D26C4, 0x31E6A5C7, 0x22B65633, 0xD0DDD530, 0x0417B1DB, 0xF67C32D8, 0xE52CC12C, 0x1747422F,
    0x49547E0B, 0xBB3FFD08, 0xA86F0EFC, 0x5A048DFF, 0x8ECEE914, 0x7CA56A17, 0x6FF599E3, 0x9D9E1AE0,
    0xD3D3E1AB, 0x21B862A8, 0x32E8915C, 0xC083125F, 0x144976B4, 0xE622F5B7, 0xF5720643, 0x07198540,
    0x590AB964, 0xAB613A67, 0xB831C993, 0x4A5A4A90, 0x9E902E7B, 0x6CFBAD78, 0x7FAB5E8C, 0x8DC0DD8F,
    0xE330A81A, 0x115B2B19, 0x020BD8ED, 0xF0605BEE, 0x24AA3F05, 0xD6C1BC06, 0xC5914FF2, 0x37FACCF1,
    0x69E9F0D5, 0x9B8273D6, 0x88D28022, 0x7AB90321, 0xAE7367CA, 0x5C18E4C9, 0x4F48173D, 0xBD23943E,
    0xF36E6F75, 0x0105EC76, 0x12551F82, 0xE03E9C81, 0x34F4F86A, 0xC69F7B69, 0xD5CF889D, 0x27A40B9E,
    0x79B737BA, 0x8BDCB4B9, 0x988C474D, 0x6AE7C44E, 0xBE2DA0A5, 0x4C4623A6, 0x5F16D052, 0xAD7D5351,
];

static WIDTH_MASK: [u64; 4] = [0xFF, 0xFFFF, 0xFFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF];

pub unsafe fn decode_ea(pip: &mut *const u8, f: &CpuFrame, modrm: u8, rex: u8) -> u64 {
    let mut ip = *pip;
    let mode = (modrm >> 6) & 3;
    let rm_low = modrm & 7;
    let rm = (rm_low | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
    let mut addr: u64 = 0;
    let mut disp: i64 = 0;

    if rm_low == 4 {
        let sib = *ip;
        ip = ip.add(1);
        let scale = (sib >> 6) & 3;
        let index = (((sib >> 3) & 7) | if (rex & 2) != 0 { 8 } else { 0 }) as usize;
        let base_low = sib & 7;
        let base = (base_low | if (rex & 1) != 0 { 8 } else { 0 }) as usize;

        if index != 4 {
            addr = addr.wrapping_add(f.gpr[index] << scale);
        }
        if !(mode == 0 && base_low == 5) {
            addr = addr.wrapping_add(f.gpr[base]);
        } else {
            disp += *(ip as *const i32) as i64;
            ip = ip.add(4);
        }
    } else if mode == 0 && rm_low == 5 {
        let rel = *(ip as *const i32) as i64;
        ip = ip.add(4);
        *pip = ip;
        return (ip as usize as i64).wrapping_add(rel) as u64;
    } else {
        addr = addr.wrapping_add(f.gpr[rm]);
    }

    if mode == 1 {
        disp += *(ip as *const i8) as i64;
        ip = ip.add(1);
    } else if mode == 2 {
        disp += *(ip as *const i32) as i64;
        ip = ip.add(4);
    }

    *pip = ip;
    (addr as i64).wrapping_add(disp) as u64
}

pub unsafe fn decode_rm_gpr(
    pip: &mut *const u8,
    f: &CpuFrame,
    modrm: u8,
    rex: u8,
    width_idx: usize,
) -> u64 {
    let mode = (modrm >> 6) & 3;
    let rm_low = modrm & 7;
    let rm = (rm_low | if (rex & 1) != 0 { 8 } else { 0 }) as usize;

    let val = if mode == 3 {
        if width_idx == 0 && rex == 0 && (4..=7).contains(&rm_low) {
            (f.gpr[(rm_low & 3) as usize] >> 8) & 0xFF
        } else {
            f.gpr[rm]
        }
    } else {
        let addr = decode_ea(pip, f, modrm, rex);
        *(addr as usize as *const u64)
    };

    val & WIDTH_MASK[width_idx]
}

pub unsafe fn decode_rm_xmm(
    pip: &mut *const u8,
    f: &CpuFrame,
    modrm: u8,
    rex: u8,
) -> XmmReg {
    let mode = (modrm >> 6) & 3;
    let rm = ((modrm & 7) | if (rex & 1) != 0 { 8 } else { 0 }) as usize;
    if mode == 3 {
        return f.xmm[rm];
    }
    let addr = decode_ea(pip, f, modrm, rex);
    *(addr as usize as *const XmmReg)
}

unsafe fn exec_pcmpstr(
    f: &mut CpuFrame,
    reg: usize,
    src: XmmReg,
    imm8: u8,
    is_explicit: bool,
    is_mask: bool,
) {
    let is_word = (imm8 & 1) != 0;
    let is_signed = (imm8 & 2) != 0;
    let agg = (imm8 >> 2) & 3;
    let pol = (imm8 >> 4) & 3;
    let out_sel = (imm8 & 0x40) != 0;
    let max_len: usize = if is_word { 8 } else { 16 };

    let mut s1 = [0i32; 16];
    let mut s2 = [0i32; 16];
    for i in 0..max_len {
        if is_word {
            s1[i] = if is_signed {
                f.xmm[reg].i16[i] as i32
            } else {
                f.xmm[reg].u16[i] as i32
            };
            s2[i] = if is_signed {
                src.i16[i] as i32
            } else {
                src.u16[i] as i32
            };
        } else {
            s1[i] = if is_signed {
                f.xmm[reg].i8[i] as i32
            } else {
                f.xmm[reg].u8[i] as i32
            };
            s2[i] = if is_signed {
                src.i8[i] as i32
            } else {
                src.u8[i] as i32
            };
        }
    }

    let mut len1 = max_len;
    let mut len2 = max_len;
    if is_explicit {
        let eax = (f.gpr[0] as i32).unsigned_abs() as usize;
        let edx = (f.gpr[2] as i32).unsigned_abs() as usize;
        len1 = eax.min(max_len);
        len2 = edx.min(max_len);
    } else {
        for i in 0..max_len {
            if s1[i] == 0 {
                len1 = i;
                break;
            }
        }
        for i in 0..max_len {
            if s2[i] == 0 {
                len2 = i;
                break;
            }
        }
    }

    let mut intres1: u16 = 0;
    if agg == 0 {
        for j in 0..len2 {
            for i in 0..len1 {
                if s1[i] == s2[j] {
                    intres1 |= 1u16 << j;
                    break;
                }
            }
        }
    } else if agg == 1 {
        for j in 0..len2 {
            let mut i = 0;
            while i + 1 < len1 {
                if s2[j] >= s1[i] && s2[j] <= s1[i + 1] {
                    intres1 |= 1u16 << j;
                    break;
                }
                i += 2;
            }
        }
    } else if agg == 2 {
        for i in 0..max_len {
            let v1 = i < len1;
            let v2 = i < len2;
            if (!v1 && !v2) || (v1 && v2 && s1[i] == s2[i]) {
                intres1 |= 1u16 << i;
            }
        }
    } else {
        for j in 0..len2 {
            let mut ok = true;
            for i in 0..len1 {
                if j + i >= len2 || s1[i] != s2[j + i] {
                    ok = false;
                    break;
                }
            }
            if ok {
                intres1 |= 1u16 << j;
            }
        }
    }

    let valid_mask = ((1u32 << max_len) - 1) as u16;
    let len2_mask = if len2 == 16 {
        0xFFFFu16
    } else {
        ((1u32 << len2) - 1) as u16
    };
    let intres2 = if pol == 1 {
        (!intres1) & valid_mask
    } else if pol == 3 {
        (intres1 & !len2_mask) | ((!intres1) & len2_mask)
    } else {
        intres1
    };

    let mut rf = f.rflags & !0x8D5u64;
    if intres2 != 0 {
        rf |= 0x01;
    }
    if len2 < max_len {
        rf |= 0x40;
    }
    if len1 < max_len {
        rf |= 0x80;
    }
    if (intres2 & 1) != 0 {
        rf |= 0x800;
    }
    f.rflags = rf;

    if is_mask {
        f.xmm[0].u64[0] = 0;
        f.xmm[0].u64[1] = 0;
        if !out_sel {
            f.xmm[0].u16[0] = intres2;
        } else {
            for i in 0..max_len {
                if (intres2 & (1u16 << i)) != 0 {
                    if is_word {
                        f.xmm[0].u16[i] = 0xFFFF;
                    } else {
                        f.xmm[0].u8[i] = 0xFF;
                    }
                }
            }
        }
    } else {
        let mut idx = max_len as u32;
        if intres2 != 0 {
            if !out_sel {
                for i in 0..max_len {
                    if (intres2 & (1u16 << i)) != 0 {
                        idx = i as u32;
                        break;
                    }
                }
            } else {
                for i in (0..max_len).rev() {
                    if (intres2 & (1u16 << i)) != 0 {
                        idx = i as u32;
                        break;
                    }
                }
            }
        }
        f.gpr[1] = idx as u64;
    }
}

#[no_mangle]
pub unsafe extern "sysv64" fn ud_dispatch(f: &mut CpuFrame) -> bool {
    let mut ip = f.rip as usize as *const u8;
    let mut has_66 = false;
    let mut has_f2 = false;
    let mut has_f3 = false;
    let mut rex = 0u8;
    loop {
        let b = *ip;
        if b == 0x66 {
            has_66 = true;
        } else if b == 0x67 {
        } else if b == 0xF2 {
            has_f2 = true;
        } else if b == 0xF3 {
            has_f3 = true;
        } else if (b & 0xF0) == 0x40 {
            rex = b;
        } else {
            break;
        }
        ip = ip.add(1);
    }
    if *ip != 0x0F {
        return false;
    }
    ip = ip.add(1);
    let op1 = *ip;
    ip = ip.add(1);
    if crate::emu_sse4a::ud_dispatch_sse4a(f, &mut ip, op1, rex, has_66, has_f2, has_f3) {
        f.rip = ip as usize as u64;
        return true;
    }
    if has_f3 && op1 == 0xB8 {
        let modrm = *ip;
        ip = ip.add(1);
        let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
        let w = if (rex & 8) != 0 {
            3
        } else if has_66 {
            1
        } else {
            2
        };
        let mut val = decode_rm_gpr(&mut ip, f, modrm, rex, w);
        let mut rf = f.rflags & !0x8D5u64;
        if val == 0 {
            rf |= 0x40;
        }
        f.rflags = rf;
        let mut cnt = 0u32;
        while val != 0 {
            cnt += POPCNT_LUT[(val & 0xFF) as usize] as u32;
            val >>= 8;
        }
        if w == 1 {
            f.gpr[reg] = (f.gpr[reg] & !0xFFFF) | (cnt as u16 as u64);
        } else {
            f.gpr[reg] = cnt as u64;
        }
        f.rip = ip as usize as u64;
        return true;
    }
    if op1 == 0x38 {
        let op2 = *ip;
        ip = ip.add(1);
        if has_f2 && (op2 == 0xF0 || op2 == 0xF1) {
            let modrm = *ip;
            ip = ip.add(1);
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let w = if op2 == 0xF0 {
                0
            } else if (rex & 8) != 0 {
                3
            } else if has_66 {
                1
            } else {
                2
            };
            let mut val = decode_rm_gpr(&mut ip, f, modrm, rex, w);
            let mut crc = f.gpr[reg] as u32;
            let bytes = 1usize << w;
            for _ in 0..bytes {
                crc = CRC32C_LUT[((crc as u8) ^ (val as u8)) as usize] ^ (crc >> 8);
                val >>= 8;
            }
            f.gpr[reg] = crc as u64;
            f.rip = ip as usize as u64;
            return true;
        }
        if has_66 && op2 == 0x37 {
            let modrm = *ip;
            ip = ip.add(1);
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let src = decode_rm_xmm(&mut ip, f, modrm, rex);
            f.xmm[reg].u64[0] = if f.xmm[reg].i64[0] > src.i64[0] { !0 } else { 0 };
            f.xmm[reg].u64[1] = if f.xmm[reg].i64[1] > src.i64[1] { !0 } else { 0 };
            f.rip = ip as usize as u64;
            return true;
        }
        ip = ip.sub(1);
    }
    if op1 == 0x3A && has_66 {
        let op2 = *ip;
        ip = ip.add(1);
        if (0x60..=0x63).contains(&op2) {
            let modrm = *ip;
            ip = ip.add(1);
            let reg = (((modrm >> 3) & 7) | if (rex & 4) != 0 { 8 } else { 0 }) as usize;
            let src = decode_rm_xmm(&mut ip, f, modrm, rex);
            let imm8 = *ip;
            ip = ip.add(1);
            exec_pcmpstr(
                f,
                reg,
                src,
                imm8,
                op2 == 0x60 || op2 == 0x61,
                op2 == 0x60 || op2 == 0x62,
            );
            f.rip = ip as usize as u64;
            return true;
        }
        ip = ip.sub(1);
    }
    if has_66 && (op1 == 0x38 || op1 == 0x3A) {
        if ud_dispatch_sse41(f, &mut ip, op1, rex) {
            f.rip = ip as usize as u64;
            return true;
        }
    }
    false
}