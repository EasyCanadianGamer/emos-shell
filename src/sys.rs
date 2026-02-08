// use core::arch::asm;

// pub fn write_str(s: &str) {
//     for b in s.bytes() {
//         unsafe {
//             syscall_write(b);
//         }
//     }
// }

// unsafe fn syscall_write(byte: u8) {
//     let _ret: u64;
//     asm!(
//         "int 0x80",
//         in("rax") 1u64,
//         in("rdi") byte as u64,
//         lateout("rax") _ret,
//         clobber_abi("C"),
//         options(nostack),
//     );
// }
use core::arch::asm;

pub fn write_str(s: &str) {
    for b in s.bytes() {
        unsafe { syscall_write(b); }
    }
}

pub fn write_byte(byte: u8) {
    unsafe { syscall_write(byte); }
}

pub fn read_byte() -> Option<u8> {
    unsafe { syscall_read() }
}

unsafe fn syscall_write(byte: u8) -> u64 {
    let ret: u64;
    asm!(
        "int 0x80",
        in("rax") 1u64,              // syscall number = 1 (write byte)
        in("rdi") byte as u64,       // arg0 = byte
        lateout("rax") ret,          // return value
        clobber_abi("C"),            // <-- IMPORTANT
        options(nostack),
    );
    ret
}

unsafe fn syscall_read() -> Option<u8> {
    let ret: u64;
    asm!(
        "int 0x80",
        in("rax") 0u64,              // syscall number = 0 (read byte)
        lateout("rax") ret,          // return value
        clobber_abi("C"),            // <-- IMPORTANT
        options(nostack),
    );

    // Syscall returns 0 on success with byte in high bits, or error
    if ret & 0x8000_0000_0000_0000 != 0 {
        None // Error
    } else {
        Some((ret & 0xFF) as u8)
    }
}
