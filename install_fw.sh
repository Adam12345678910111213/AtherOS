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

cat << 'INNER' > "$CHROOT/install_fw.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

cat << 'SOURCES' > /etc/apt/sources.list
deb http://deb.debian.org/debian trixie main contrib non-free non-free-firmware
deb http://security.debian.org/debian-security trixie-security main contrib non-free non-free-firmware
SOURCES

apt-get update
apt-get install -y --no-install-recommends \
    ca-certificates \
    firmware-linux \
    firmware-linux-nonfree \
    firmware-iwlwifi \
    firmware-realtek \
    firmware-atheros \
    firmware-brcm80211 \
    firmware-mediatek \
    wpasupplicant \
    network-manager \
    network-manager-gnome

systemctl enable NetworkManager
apt-get clean
rm -rf /var/lib/apt/lists/*
INNER

chmod +x "$CHROOT/install_fw.sh"
chroot "$CHROOT" /install_fw.sh
rm -f "$CHROOT/install_fw.sh"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Vsetky Wi-Fi a LAN firmvery su pridane do $OUT_ISO"