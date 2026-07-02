// eBPF programs can't like the standard library and don't use a main() entry point.
#![no_std]
#![no_main]

// Need to specify a panic handler for no_std programs.
// In practice, this is never called because the eBPF verifier will reject any program that can panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// Declare GPL license to allow this program to use GPL-only helpers.
#[link_section = "license"]
#[no_mangle]
static LICENSE: [u8; 4] = *b"GPL\0";
