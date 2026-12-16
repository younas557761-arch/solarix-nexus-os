# Build and test

Requirements: Linux/WSL2, Rust nightly, rust-src, llvm-tools-preview, QEMU x86_64 and OVMF UEFI firmware.

This is an early kernel foundation, not yet a turnkey ISO builder. First engineering gate: pin compatible bootloader tooling, produce a UEFI disk image, and verify boot in QEMU.

```sh
rustup toolchain install nightly --component rust-src --component llvm-tools-preview
rustup target add x86_64-unknown-none --toolchain nightly
cargo +nightly check --workspace
```

VGA and serial routines are bring-up diagnostics, not full drivers.
