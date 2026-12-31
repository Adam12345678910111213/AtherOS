#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

cp /mnt/c/users/adamu/Desktop/atheros/grub.cfg "$ISO_DIR/boot/grub/grub.cfg"
cp -fL "$CHROOT/vmlinuz" "$ISO_DIR/live/vmlinuz"
cp -fL "$CHROOT/initrd.img" "$ISO_DIR/live/initrd"

grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! AtherOS.iso s podporou ukladania dat (persistence) je pripraveny."