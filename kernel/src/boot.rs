//! Early boot diagnostics.
use bootloader_api::BootInfo;

pub fn report(_info: &BootInfo) {
    crate::serial::write("NEXUS: boot information received.\\n");
}
