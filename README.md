# SOLARIX NEXUS OS

An independent x86_64 operating-system research project built in Rust. The repository contains an early freestanding kernel foundation and a Vercel-hosted information portal.

> **Current maturity:** early kernel bring-up. This is not yet a finished desktop OS, installable ISO, or Linux replacement.

## Implemented
- Rust workspace targeting `x86_64-unknown-none`.
- UEFI bootloader API entry point.
- Minimal COM1 serial and VGA text diagnostics.
- CPU halt and interrupt-control wrappers.
- Boot information diagnostic hook.
- GitHub Actions cross-target compile check.
- Public project portal deployed on Vercel.

## Build check

```sh
rustup toolchain install nightly --component rust-src --component llvm-tools-preview
rustup target add x86_64-unknown-none --toolchain nightly
cargo check --workspace --target x86_64-unknown-none
```

## Next release gates
1. Integrate and pin a compatible UEFI image builder.
2. Produce a bootable disk image and verify it under QEMU + OVMF.
3. Implement memory management, exceptions/interrupts, scheduler and syscalls.
4. Add storage/input drivers, VFS, networking and process isolation.
5. Build the native graphical desktop, installer and update mechanism.
6. Test on supported physical hardware before calling a release stable.

See [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md), [status](docs/STATUS.md) and [build guide](docs/BUILDING.md).

## Project portal
https://solarix-nexus-iwcof3dxm-younas557761-arch.vercel.app
