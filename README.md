# AtherOS 1.0

**AtherOS** is a 64-bit operating system project featuring both a custom bare-metal Rust kernel (`x86_64-unknown-none`) and a ready-to-boot **Hybrid Desktop Live ISO Edition** for real PCs (BIOS & UEFI) and QEMU.

## Video Walkthrough

Watch the full architecture overview and live system capture on YouTube:
- **YouTube:** https://www.youtube.com/watch?v=c3sdGRSC1nI

## Key Features

- **AtherUI Desktop:** Clean, dark-mode interface with custom vector branding, Start menu (`Win` key), and persistent USB storage support.
- **Full Web & Media Ready:** Pre-installed Mozilla Firefox ESR, PipeWire audio with SOF firmware, and full Wi-Fi/Ethernet hardware support.
- **Windows Compatibility:** Built-in `Wine` layer to run `.exe` applications alongside native archive management (`.zip`, `.7z`).
- **Hidden Windows-Style God Mode:** Create a folder named `GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}` on the desktop (or press `Win + G`) to unlock the full system control panel.
- **Bare-Metal Rust Kernel (`kernel/`):** Includes the original custom `no_std` Rust kernel with a 4 MB heap allocator, PS/2 drivers, NE2000 PCI networking, and TCP/IP stack.

## System Requirements

- **Live Desktop ISO:** 2 GB RAM minimum (4 GB recommended)
- **Rust Kernel (kernel/):** 16 MB RAM minimum

## Download & Boot

1. Download **`AtherOS.iso`** from the [Releases](../../releases) section.
2. Flash it to a USB drive using **Rufus** (select **DD Image mode** for Legacy BIOS or **ISO mode** for UEFI) or boot it directly in **QEMU / VirtualBox**.

## Community & Support

Found a bug, need help booting on your hardware, or want to suggest features for AtherOS 1.1?
* Reddit Community: [r/AtherOS](https://www.reddit.com/r/AtherOS/)

## License

MIT License
