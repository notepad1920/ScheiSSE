#![no_std]
#![allow(non_snake_case)]

use core::arch::{asm, naked_asm};
use core::panic::PanicInfo;

#[path = "emu-sse41.rs"]
pub mod emu_sse41;

#[path = "emu-sse42.rs"]
pub mod emu_sse42;

#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub union XmmReg {
    pub u8: [u8; 16],
    pub u16: [u16; 8],
    pub u32: [u32; 4],
    pub u64: [u64; 2],
    pub i8: [i8; 16],
    pub i16: [i16; 8],
    pub i32: [i32; 4],
    pub i64: [i64; 2],
    pub f32: [f32; 4],
    pub f64: [f64; 2],
}

impl XmmReg {
    #[inline(always)]
    pub const fn zeroed() -> Self {
        Self { u64: [0, 0] }
    }
}

#[repr(C, packed)]
pub struct CpuFrame {
    pub xmm: [XmmReg; 16],
    pub gpr: [u64; 16],
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

#[repr(C, packed)]
struct IdtEntry64 {
    off_low: u16,
    sel: u16,
    ist: u8,
    attr: u8,
    off_mid: u16,
    off_high: u32,
    zero: u32,
}

#[repr(C, packed)]
struct Idtr64 {
    limit: u16,
    base: u64,
}

#[no_mangle]
pub static mut old_ud_handler: u64 = 0;

#[link(name = "ntoskrnl")]
extern "system" {
    fn KeQueryActiveProcessors() -> u64;
    fn KeSetSystemAffinityThread(Affinity: u64);
    fn KeRevertToUserAffinityThread();
}

#[link_section = ".text.entry"]
pub unsafe fn usse_install_ud_hook() {
    let mut rflags: u64;
    let mut cr0: u64;

    asm!(
        "pushfq",
        "pop {0}",
        "cli",
        "mov {1}, cr0",
        out(reg) rflags,
        out(reg) cr0,
        options(nostack)
    );

    asm!(
        "mov cr0, {0}",
        in(reg) cr0 & !(1u64 << 16),
        options(nostack)
    );

    let mut idtr = Idtr64 { limit: 0, base: 0 };
    asm!("sidt [{0}]", in(reg) &mut idtr, options(nostack));

    let idt_base = idtr.base as *mut IdtEntry64;
    let ud = &mut *idt_base.add(0x06);

    let cur = (ud.off_low as u64)
        | ((ud.off_mid as u64) << 16)
        | ((ud.off_high as u64) << 32);
    let dst = ud_stub as *const () as usize as u64;

    if cur != dst {
        if old_ud_handler == 0 {
            old_ud_handler = cur;
        }
        ud.off_low = (dst & 0xFFFF) as u16;
        ud.off_mid = ((dst >> 16) & 0xFFFF) as u16;
        ud.off_high = ((dst >> 32) & 0xFFFFFFFF) as u32;
    }

    asm!(
        "mov cr0, {0}",
        "push {1}",
        "popfq",
        in(reg) cr0,
        in(reg) rflags,
        options(nostack)
    );
}

#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn ud_stub() {
    naked_asm!(
        "test byte ptr [rsp + 8], 3",
        "jz 2f",
        "swapgs",
        "2:",
        "push r15",
        "push r14",
        "push r13",
        "push r12",
        "push r11",
        "push r10",
        "push r9",
        "push r8",
        "push rdi",
        "push rsi",
        "push rbp",
        "push qword ptr [rsp + 112]",
        "push rbx",
        "push rdx",
        "push rcx",
        "push rax",
        "sub rsp, 256",
        "movups [rsp + 0], xmm0",
        "movups [rsp + 16], xmm1",
        "movups [rsp + 32], xmm2",
        "movups [rsp + 48], xmm3",
        "movups [rsp + 64], xmm4",
        "movups [rsp + 80], xmm5",
        "movups [rsp + 96], xmm6",
        "movups [rsp + 112], xmm7",
        "movups [rsp + 128], xmm8",
        "movups [rsp + 144], xmm9",
        "movups [rsp + 160], xmm10",
        "movups [rsp + 176], xmm11",
        "movups [rsp + 192], xmm12",
        "movups [rsp + 208], xmm13",
        "movups [rsp + 224], xmm14",
        "movups [rsp + 240], xmm15",
        "mov rbx, rsp",
        "mov rdi, rsp",
        "and rsp, -16",
        "sub rsp, 32",
        "sti",
        "call {ud_dispatch}",
        "cli",
        "mov rsp, rbx",
        "movups xmm0, [rsp + 0]",
        "movups xmm1, [rsp + 16]",
        "movups xmm2, [rsp + 32]",
        "movups xmm3, [rsp + 48]",
        "movups xmm4, [rsp + 64]",
        "movups xmm5, [rsp + 80]",
        "movups xmm6, [rsp + 96]",
        "movups xmm7, [rsp + 112]",
        "movups xmm8, [rsp + 128]",
        "movups xmm9, [rsp + 144]",
        "movups xmm10, [rsp + 160]",
        "movups xmm11, [rsp + 176]",
        "movups xmm12, [rsp + 192]",
        "movups xmm13, [rsp + 208]",
        "movups xmm14, [rsp + 224]",
        "movups xmm15, [rsp + 240]",
        "add rsp, 256",
        "test al, al",
        "jz 3f",
        "pop rax",
        "pop rcx",
        "pop rdx",
        "pop rbx",
        "add rsp, 8",
        "pop rbp",
        "pop rsi",
        "pop rdi",
        "pop r8",
        "pop r9",
        "pop r10",
        "pop r11",
        "pop r12",
        "pop r13",
        "pop r14",
        "pop r15",
        "test byte ptr [rsp + 8], 3",
        "jz 4f",
        "swapgs",
        "4:",
        "iretq",
        "3:",
        "pop rax",
        "pop rcx",
        "pop rdx",
        "pop rbx",
        "add rsp, 8",
        "pop rbp",
        "pop rsi",
        "pop rdi",
        "pop r8",
        "pop r9",
        "pop r10",
        "pop r11",
        "pop r12",
        "pop r13",
        "pop r14",
        "pop r15",
        "test byte ptr [rsp + 8], 3",
        "jz 5f",
        "swapgs",
        "5:",
        "jmp qword ptr [rip + {old_ud_handler}]",
        ud_dispatch = sym emu_sse42::ud_dispatch,
        old_ud_handler = sym old_ud_handler,
    );
}

extern "system" fn run_emu(_ctx: u64) -> u64 {
    unsafe {
        usse_install_ud_hook();
    }
    0
}

#[no_mangle]
pub extern "system" fn DriverEntry(_a: *mut core::ffi::c_void, _b: *mut core::ffi::c_void) -> u32 {
    unsafe {
        let mask = KeQueryActiveProcessors();
        for cpu in 0..64 {
            if (mask & (1u64 << cpu)) != 0 {
                KeSetSystemAffinityThread(1u64 << cpu);
                usse_install_ud_hook();
            }
        }
        KeRevertToUserAffinityThread();
    }
    0
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}
