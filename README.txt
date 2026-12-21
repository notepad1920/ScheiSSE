ScheiSSE
Ring-0 SSE4.1-4.2 emulator written in Rust.

Requirements
Windows XP x64 / Server 2003 x64: Works out of the box.
Windows Vista+: Requires PatchGuard and DSE disabled (e.g. EfiGuard or UPGDSED).

Usage
Run install.cmd as Administrator and reboot.
To uninstall, run remove.cmd as Administrator and reboot.

Build
Requires MSYS2 (CLANG64) with mingw-w64-clang-x86_64-rust:
./build.sh

License
LGPL-3.0-or-later. See COPYING.LESSER and COPYING.
