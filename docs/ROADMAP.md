# SOLARIX NEXUS OS Roadmap

## Foundation
- [x] Rust workspace and x86_64 freestanding target
- [x] UEFI bootloader API entry point
- [x] Serial diagnostics and basic VGA text output
- [ ] Verified QEMU boot and CI build

## Kernel
- [ ] Physical/virtual memory managers
- [ ] GDT, IDT, exception and interrupt handling
- [ ] APIC timer and preemptive scheduler
- [ ] User/kernel separation and syscall ABI
- [ ] PCI enumeration and storage/input drivers
- [ ] VFS and persistent filesystem
- [ ] TCP/IP networking

## Platform
- [ ] Capability-based security and process isolation
- [ ] Native compositor, window manager and input stack
- [ ] Package manager and signed application format
- [ ] Settings, monitoring and update service
- [ ] Optional local/cloud AI service integration

A milestone is complete only after implementation, tests and documented emulator/hardware validation. No claim of Linux superiority is made without comparative evidence.
