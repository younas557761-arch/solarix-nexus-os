#![no_std]
#![no_main]
use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;
mod serial;
mod vga;
entry_point!(kernel_main);
fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    serial::init();
    serial::write("SOLARIX NEXUS OS kernel entry reached.\n");
    vga::clear();
    vga::write("SOLARIX NEXUS OS\nKernel booted. Early development build.\n");
    loop { x86_64::instructions::hlt(); }
}
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { serial::write("KERNEL PANIC\n"); loop { x86_64::instructions::hlt(); } }
