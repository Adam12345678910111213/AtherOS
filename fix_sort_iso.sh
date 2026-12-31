#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

cp -fL "$CHROOT/vmlinuz" "$ISO_DIR/live/vmlinuz"
cp -fL "$CHROOT/initrd.img" "$ISO_DIR/live/initrd"

grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

ls -lh "$ISO_DIR/live/" "$OUT_ISO"
echo "HOTOVO! Jadro je ulozene na zaciatku $OUT_ISO"