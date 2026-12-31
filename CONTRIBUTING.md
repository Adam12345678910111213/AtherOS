# Contributing to AtherOS

Contributions are welcome across kernel subsystems, hardware drivers, and user-space tooling.

## Code Style

- Keep kernel code strictly `#![no_std]` and free of external runtime dependencies.
- Document unsafe blocks with clear invariants explaining hardware or memory assumptions.
- Test all changes inside QEMU before opening a pull request.