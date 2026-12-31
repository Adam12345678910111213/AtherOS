#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Vytvorenie cisteho vypinacieho a restartovacieho skriptu (najprv ukonci grafiku LightDM)
cat << 'POWER' > "$CHROOT/usr/local/bin/ather-power"
#!/bin/bash
ACTION="$1"
pkill -9 firefox-esr 2>/dev/null || true
sudo chvt 1 2>/dev/null || true
sudo systemctl stop lightdm 2>/dev/null || true
sleep 0.5
if [ "$ACTION" = "reboot" ]; then
    sudo systemctl reboot --force
else
    sudo systemctl poweroff --force
fi
POWER
chmod +x "$CHROOT/usr/local/bin/ather-power"

# 2. Prepojenie tlacidiel Shut Down a Restart v Start menu na ather-power
sed -i 's|Shut Down,.*|Shut Down,/usr/local/bin/ather-power poweroff,system-shutdown|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"
sed -i 's|Restart,.*|Restart,/usr/local/bin/ather-power reboot,system-reboot|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"
chown -R 1000:1000 "$CHROOT/home/user/.config"

# 3. Pridanie acpi=force do GRUBu pre spolahlive vypnutie hardveru
sed -i 's/noprompt/noprompt acpi=force reboot=acpi/g' "$ISO_DIR/boot/grub/grub.cfg"

# 4. Zabalenie noveho SquashFS a ISO
mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Bezpecne vypnutie a restart bez modrej obrazovky su ulozene v $OUT_ISO"