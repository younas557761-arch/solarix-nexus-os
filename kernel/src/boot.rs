//! Early boot diagnostics and boot information checks.
use bootloader_api::BootInfo;

pub fn report(info: &BootInfo) {
    crate::serial::write("NEXUS: boot information received.\\n");
    if info.framebuffer.as_ref().is_some() {
        crate::serial::write("NEXUS: framebuffer metadata available.\\n");
    } else {
        crate::serial::write("NEXUS: no framebuffer supplied by bootloader.\\n");
    }
}
