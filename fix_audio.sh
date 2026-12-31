#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

mount --bind /dev "$CHROOT/dev"
mount -t proc proc "$CHROOT/proc"
mount -t sysfs sysfs "$CHROOT/sys"

cleanup() {
    umount -lf "$CHROOT/dev" 2>/dev/null || true
    umount -lf "$CHROOT/proc" 2>/dev/null || true
    umount -lf "$CHROOT/sys" 2>/dev/null || true
}
trap cleanup EXIT

chroot "$CHROOT" bash -c "
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends pipewire pipewire-pulse wireplumber alsa-utils firmware-sof-signed
systemctl --global enable pipewire pipewire-pulse wireplumber || true
apt-get clean
rm -rf /var/lib/apt/lists/*
"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Zvuk (PipeWire + SOF firmware) je ulozeny v $OUT_ISO"