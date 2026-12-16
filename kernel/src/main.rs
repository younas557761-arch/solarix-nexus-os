#![no_std]
#![no_main]
use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;
mod arch;
mod boot;
mod serial;
mod vga;
entry_point!(kernel_main);
fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    arch::disable_interrupts();
    serial::init();
    serial::write("SOLARIX NEXUS OS kernel entry reached.\\n");
    boot::report(boot_info);
    vga::clear();
    vga::write("SOLARIX NEXUS OS\\nKernel entry reached. Early development build.\\n");
    loop { arch::halt(); }
}
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    arch::disable_interrupts();
    serial::write("NEXUS KERNEL PANIC\\n");
    loop { arch::halt(); }
}
