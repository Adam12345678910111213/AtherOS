#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

apt-get install -y dosfstools mtools grub-efi-amd64-bin xorriso

mount --bind /dev "$CHROOT/dev"
mount -t proc proc "$CHROOT/proc"
mount -t sysfs sysfs "$CHROOT/sys"

cleanup() {
    umount -lf "$CHROOT/dev" 2>/dev/null || true
    umount -lf "$CHROOT/proc" 2>/dev/null || true
    umount -lf "$CHROOT/sys" 2>/dev/null || true
}
trap cleanup EXIT

chroot "$CHROOT" bash -c "sed -i 's/MODULES=dep/MODULES=most/' /etc/initramfs-tools/initramfs.conf && update-initramfs -u -k all"

cleanup

cp -L "$CHROOT/vmlinuz" "$ISO_DIR/live/vmlinuz"
cp -L "$CHROOT/initrd.img" "$ISO_DIR/live/initrd"

mkdir -p "$ISO_DIR/EFI/BOOT"
grub-mkstandalone \
    --format=x86_64-efi \
    --output="$ISO_DIR/EFI/BOOT/BOOTX64.EFI" \
    --locales="" \
    --fonts="" \
    "boot/grub/grub.cfg=$ISO_DIR/boot/grub/grub.cfg"

rm -f "$ISO_DIR/boot/grub/efiboot.img"
dd if=/dev/zero of="$ISO_DIR/boot/grub/efiboot.img" bs=1M count=16
mkfs.vfat "$ISO_DIR/boot/grub/efiboot.img"
mmd -i "$ISO_DIR/boot/grub/efiboot.img" ::/EFI ::/EFI/BOOT
mcopy -i "$ISO_DIR/boot/grub/efiboot.img" "$ISO_DIR/EFI/BOOT/BOOTX64.EFI" ::/EFI/BOOT/BOOTX64.EFI

xorriso -as mkisofs \
    -iso-level 3 \
    -full-iso9660-filenames \
    -volid "ATHEROS_LIVE" \
    -eltorito-alt-boot \
    -e boot/grub/efiboot.img \
    -no-emul-boot \
    -isohybrid-gpt-basdat \
    -output "$OUT_ISO" \
    "$ISO_DIR"

ls -lh "$ISO_DIR/live/" "$OUT_ISO"