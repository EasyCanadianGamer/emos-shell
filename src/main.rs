








#![no_std]
#![no_main]

/**
 * System call wrappers for byte I/O.
 */
mod sys;

use core::arch::naked_asm;

#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.start")]
/**
 * Entry point: align stack, call rust_main, then halt loop.
 */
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
/**
 * Main shell loop.
 * 
 * Prints "EMOS> " prompt, reads input character-by-character:
 * - Echoes printable chars (32-126).
 * - Handles backspace (erase).
 * - On enter (\r/\n), prints newline and restarts prompt.
 */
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
/**
 * Panic handler: infinite pause loop.
 */
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        unsafe { core::arch::asm!("pause", options(nomem, nostack, preserves_flags)); }
    }
}
