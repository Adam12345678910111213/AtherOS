# AtherOS 1.0

**AtherOS** is a modern, lightweight 64-bit operating system project featuring both a custom bare-metal Rust kernel (`x86_64-unknown-none`) and a ready-to-boot **Desktop Live ISO Edition** built for real hardware and virtual machines.

## Key Features

- **AtherUI Desktop:** Clean, dark-mode interface with custom vector branding, Start menu (`Win` key), and persistent USB storage support.
- **Full Web & Media Ready:** Pre-installed Mozilla Firefox ESR, PipeWire audio with SOF firmware, and full Wi-Fi/Ethernet hardware support.
- **Windows Compatibility:** Built-in `Wine` layer to run `.exe` applications alongside native archive management (`.zip`, `.7z`).
- **Hidden Windows-Style God Mode:** Create a folder named `GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}` on the desktop (or press `Win + G`) to unlock the full system control panel.
- **Bare-Metal Rust Kernel (`kernel/`):** Includes the original custom `no_std` Rust kernel with a 4 MB heap allocator, PS/2 drivers, NE2000 PCI networking, and TCP/IP stack.

## Download & Boot

1. Download **`AtherOS.iso`** from the [Releases](../../releases) section.
2. Flash it to a USB drive using **Rufus** (select **DD Image mode** for Legacy BIOS or **ISO mode** for UEFI) or boot it directly in **QEMU / VirtualBox**.

## License

MIT License