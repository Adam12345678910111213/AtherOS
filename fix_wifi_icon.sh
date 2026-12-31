#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Oprava duplicitneho S v tint2rc (PLTSC obsahuje iba jeden Systray 'S')
sed -i 's/panel_items = .*/panel_items = PLTSC/' "$CHROOT/home/user/.config/tint2/tint2rc"

# 2. Spustenie nm-applet --indicator s kratkym oneskorenim po starte tint2, aby ho lista zachytila
cat << 'AUTOSTART' > "$CHROOT/home/user/.config/openbox/autostart"
/usr/local/bin/ather-wifi-init &
/usr/local/bin/ather-godmode-watcher &
pulseaudio --start &
xcape -e 'Super_L=Super_L' &
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
(sleep 1 && nm-applet --indicator) &
pcmanfm --desktop &
AUTOSTART

chown -R 1000:1000 "$CHROOT/home/user/.config"

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Ikona Wi-Fi v spodnej liste je opravena v $OUT_ISO"