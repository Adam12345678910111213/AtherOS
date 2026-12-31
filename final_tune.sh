#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Okamzite hardverove vypnutie a restart bez zaseknutia na modrej obrazovke
cat << 'POWER' > "$CHROOT/usr/local/bin/ather-power"
#!/bin/bash
sync
if [ "$1" = "reboot" ]; then
    sudo /sbin/reboot -f
else
    sudo /sbin/poweroff -f
fi
POWER
chmod +x "$CHROOT/usr/local/bin/ather-power"

# 2. Cisty start plochy (bez automatickeho otvarania Firefoxu)
cat << 'AUTOSTART' > "$CHROOT/home/user/.config/openbox/autostart"
pulseaudio --start &
nm-applet &
xcape -e 'Super_L=Super_L' &
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
pcmanfm --desktop &
AUTOSTART

# 3. Vytvorenie nastroja "God Mode" (Centralny ovladaci panel AtherOS)
cat << 'GODSCRIPT' > "$CHROOT/usr/local/bin/ather-godmode"
#!/bin/bash
while true; do
    clear
    echo "===================================================="
    echo "         ATHEROS 1.0 - GOD MODE CONTROL PANEL       "
    echo "===================================================="
    echo "  1) Wi-Fi & Network Settings (nmtui)"
    echo "  2) Audio & Volume Mixer (alsamixer)"
    echo "  3) System Monitor & Processes (top)"
    echo "  4) Disk & USB Partitions (lsblk + fdisk)"
    echo "  5) Enable USB Persistence Storage (Save Data)"
    echo "  6) Root System Shell (bash)"
    echo "  0) Exit God Mode"
    echo "===================================================="
    read -p "Vyber moznost [0-6]: " choice
    case "$choice" in
        1) nmtui ;;
        2) alsamixer ;;
        3) top ;;
        4) lsblk -f; echo ""; read -p "Stlac Enter..." ;;
        5)
            echo "Hladam USB disk pre vytvorenie trvaleho uloziska (persistence)..."
            USB_DEV=$(lsblk -no PKNAME $(findmnt -no SOURCE /run/live/medium 2>/dev/null) 2>/dev/null | head -n 1)
            if [ -n "$USB_DEV" ]; then
                echo "Najdeny USB disk: /dev/$USB_DEV"
                echo "Vytvaram oddiel persistence na volnom mieste..."
                echo -e "n\np\n3\n\n\nw" | sudo fdisk "/dev/$USB_DEV" 2>/dev/null || true
                sudo partprobe "/dev/$USB_DEV" 2>/dev/null || true
                sleep 1
                sudo mkfs.ext4 -F -L persistence "/dev/${USB_DEV}3"
                sudo mkdir -p /mnt/persist_setup
                sudo mount "/dev/${USB_DEV}3" /mnt/persist_setup
                echo "/ union" | sudo tee /mnt/persist_setup/persistence.conf > /dev/null
                sudo umount /mnt/persist_setup
                echo "HOTOVO! Po restarte sa uz vsetky subory a nastavenia budu ukladat na USB!"
            else
                echo "Nepodarilo sa automaticky najst USB oddiel."
            fi
            read -p "Stlac Enter..."
            ;;
        6) sudo bash ;;
        0) exit 0 ;;
    esac
done
GODSCRIPT
chmod +x "$CHROOT/usr/local/bin/ather-godmode"

# 4. Ikona "God Mode" na pracovnej ploche a v Start menu
cat << 'GODDESK' > "$CHROOT/home/user/Desktop/GodMode.desktop"
[Desktop Entry]
Type=Application
Name=God Mode
Exec=lxterminal -e /usr/local/bin/ather-godmode
Icon=preferences-system
Terminal=false
GODDESK
chmod +x "$CHROOT/home/user/Desktop/GodMode.desktop"

if ! grep -q "God Mode" "$CHROOT/home/user/.config/openbox/menu.xml"; then
    sed -i 's|<separator />|<item label="God Mode" icon="/usr/share/atheros/icons/terminal.png"><action name="Execute"><command>lxterminal -e /usr/local/bin/ather-godmode</command></action></item>\n    <separator />|' "$CHROOT/home/user/.config/openbox/menu.xml"
fi

chown -R 1000:1000 "$CHROOT/home/user/.config" "$CHROOT/home/user/Desktop"

# 5. Zabalenie noveho SquashFS a ISO
mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! AtherOS.iso je aktualizovane na ploche!"