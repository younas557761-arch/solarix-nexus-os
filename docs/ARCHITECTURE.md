# Architecture

NEXUS targets x86_64 UEFI machines. A bootloader transfers control to a freestanding Rust kernel. Hardware access remains isolated at driver boundaries.

Principles: memory safety by default; unsafe code limited to hardware boundaries; least privilege; reproducible builds; auditable updates; optional AI that never gates core boot; no unsupported compatibility/performance claims.
