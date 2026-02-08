

// #![no_std]
// #![no_main]

// #[unsafe(no_mangle)]
// pub extern "C" fn _start() -> ! {
//     loop {
//         unsafe {
//             core::arch::asm!(
//                 "pause",
//                 options(nomem, nostack, preserves_flags)
//             );
//         }
//     }
// }

// use core::panic::PanicInfo;

// #[panic_handler]
// fn panic(_: &PanicInfo) -> ! {
//     loop {
//         unsafe {
//             core::arch::asm!(
//                 "pause",
//                 options(nomem, nostack, preserves_flags)
//             );
//         }
//     }
// }







#![no_std]
#![no_main]

mod sys;

use core::arch::naked_asm;

#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.start")]
pub unsafe extern "C" fn _start() -> ! {
    naked_asm!(
        "and rsp, -16",
        "sub rsp, 16",
        "mov qword ptr [rsp], 0",
        "call {rust_main}",
        "2:",
        "hlt",
        "jmp 2b",
        rust_main = sym rust_main,
    );
}

#[unsafe(no_mangle)]
extern "C" fn rust_main() -> ! {
    loop {
        // Print prompt
        sys::write_str("EMOS> ");

        // Read and echo input character by character
        loop {
            match sys::read_byte() {
                Some(b'\r') | Some(b'\n') => {
                    // Enter pressed - new prompt
                    sys::write_str("\n");
                    break;
                }
                Some(0x08) | Some(0x7f) => {
                    // Backspace - erase character
                    sys::write_byte(0x08); // backspace
                    sys::write_byte(b' '); // space
                    sys::write_byte(0x08); // backspace again
                }
                Some(byte) if byte >= 32 && byte <= 126 => {
                    // Printable character - echo it
                    sys::write_byte(byte);
                }
                _ => {
                    // Ignore other characters
                }
            }
        }
    }
}

use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        unsafe { core::arch::asm!("pause", options(nomem, nostack, preserves_flags)); }
    }
}
