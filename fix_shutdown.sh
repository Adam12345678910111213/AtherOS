#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Pridanie 'noprompt' do GRUBu, aby live-boot necakal na Enter pri vypnuti USB
sed -i 's/boot=live components/boot=live components noprompt/g' "$ISO_DIR/boot/grub/grub.cfg"

# 2. Skratenie timeoutu sluzieb pri vypinani z 90s na 5s
mkdir -p "$CHROOT/etc/systemd/system.conf.d"
printf "[Manager]\nDefaultTimeoutStopSec=5s\n" > "$CHROOT/etc/systemd/system.conf.d/fast-shutdown.conf"

# 3. Okamzite vypnutie a restart v Start menu
sed -i 's|Shut Down,systemctl poweroff,system-shutdown|Shut Down,sudo systemctl poweroff,system-shutdown|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"
sed -i 's|Restart,systemctl reboot,system-reboot|Restart,sudo systemctl reboot,system-reboot|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"

chown -R 1000:1000 "$CHROOT/home/user/.config"

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Okamzite vypinanie (noprompt + 5s timeout) je ulozene v $OUT_ISO"