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

cat << 'INNER' > "$CHROOT/install_godmode.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

apt-get update
apt-get install -y --no-install-recommends \
    network-manager-gnome \
    polkitd pkexec \
    lxappearance \
    arandr \
    gparted \
    htop \
    pavucontrol \
    rfkill

# Povolenie spravy Wi-Fi a siete pre pouzivatela 'user' bez hesla
mkdir -p /etc/polkit-1/rules.d
cat << 'POLKIT' > /etc/polkit-1/rules.d/50-networkmanager.rules
polkit.addRule(function(action, subject) {
    if (action.id.indexOf("org.freedesktop.NetworkManager.") == 0 && subject.isInGroup("sudo")) {
        return polkit.Result.YES;
    }
});
POLKIT

# Odblokovanie Wi-Fi pri starte (rfkill unblock)
cat << 'UNBLOCK' > /usr/local/bin/ather-wifi-init
#!/bin/bash
sudo rfkill unblock all 2>/dev/null || true
sudo systemctl restart NetworkManager 2>/dev/null || true
UNBLOCK
chmod +x /usr/local/bin/ather-wifi-init

# Zapnutie systemovej listy (System Tray 'S') v tint2, aby bola vidiet ikona Wi-Fi a zvuku
sed -i 's/panel_items = PLTSC/panel_items = PLTSSC/' /home/user/.config/tint2/tint2rc || true
if ! grep -q "systray_padding" /home/user/.config/tint2/tint2rc; then
cat << 'SYSTRAY' >> /home/user/.config/tint2/tint2rc

systray_padding = 4 2 4
systray_background_id = 0
systray_sort = ascending
systray_icon_size = 20
SYSTRAY
fi

# Aktualizacia autostartu (odblokovanie Wi-Fi + ikona siete v liste)
cat << 'AUTOSTART' > /home/user/.config/openbox/autostart
/usr/local/bin/ather-wifi-init &
pulseaudio --start &
nm-applet &
xcape -e 'Super_L=Super_L' &
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
pcmanfm --desktop &
AUTOSTART

# Vytvorenie priecinka "God Mode" na ploche presne ako vo Windows 11
rm -f /home/user/Desktop/GodMode.desktop
GOD_DIR="/home/user/Desktop/God Mode"
mkdir -p "$GOD_DIR"

cat << 'EOF' > "$GOD_DIR/01_WiFi_and_Network.desktop"
[Desktop Entry]
Type=Application
Name=Wi-Fi & Network Connections
Exec=nm-connection-editor
Icon=network-wireless
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/02_Sound_Mixer.desktop"
[Desktop Entry]
Type=Application
Name=Sound & Volume Control
Exec=pavucontrol
Icon=multimedia-volume-control
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/03_Display_Resolution.desktop"
[Desktop Entry]
Type=Application
Name=Display & Screen Resolution
Exec=arandr
Icon=video-display
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/04_Appearance_Themes.desktop"
[Desktop Entry]
Type=Application
Name=Themes, Icons & Fonts
Exec=lxappearance
Icon=preferences-desktop-theme
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/05_Disk_Manager.desktop"
[Desktop Entry]
Type=Application
Name=Disk & Partition Manager (GParted)
Exec=sudo gparted
Icon=drive-harddisk
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/06_Task_Manager.desktop"
[Desktop Entry]
Type=Application
Name=Task Manager & CPU Monitor
Exec=lxterminal -e htop
Icon=utilities-system-monitor
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/07_Enable_USB_Save.desktop"
[Desktop Entry]
Type=Application
Name=Enable USB Persistence (Save Data)
Exec=lxterminal -e /usr/local/bin/ather-persist-setup
Icon=media-flash
Terminal=false
EOF

cat << 'EOF' > "$GOD_DIR/08_Root_Terminal.desktop"
[Desktop Entry]
Type=Application
Name=Administrator Root Terminal
Exec=lxterminal -e sudo bash
Icon=utilities-terminal
Terminal=false
EOF

# Skript pre jednorazove zapnutie ukladania dat na USB
cat << 'PERSIST' > /usr/local/bin/ather-persist-setup
#!/bin/bash
echo "=== Nastavenie trvaleho ukladania dat na USB (Persistence) ==="
USB_DEV=$(lsblk -no PKNAME $(findmnt -no SOURCE /run/live/medium 2>/dev/null) 2>/dev/null | head -n 1)
if [ -n "$USB_DEV" ]; then
    echo "Najdeny USB disk: /dev/$USB_DEV"
    echo -e "n\np\n3\n\n\nw" | sudo fdisk "/dev/$USB_DEV" 2>/dev/null || true
    sudo partprobe "/dev/$USB_DEV" 2>/dev/null || true
    sleep 2
    sudo mkfs.ext4 -F -L persistence "/dev/${USB_DEV}3"
    sudo mkdir -p /mnt/persist_setup
    sudo mount "/dev/${USB_DEV}3" /mnt/persist_setup
    echo "/ union" | sudo tee /mnt/persist_setup/persistence.conf > /dev/null
    sudo umount /mnt/persist_setup
    echo "HOTOVO! Teraz restartuj PC a vsetky zmeny sa uz budu ukladat."
else
    echo "USB disk sa nenasiel alebo uz je pripojeny."
fi
read -p "Stlac Enter pre zatvorenie..."
PERSIST
chmod +x /usr/local/bin/ather-persist-setup

chmod +x "$GOD_DIR"/*.desktop
sed -i 's|lxterminal -e /usr/local/bin/ather-godmode|pcmanfm "/home/user/Desktop/God Mode"|g' /home/user/.config/openbox/menu.xml

chown -R 1000:1000 /home/user/.config /home/user/Desktop
apt-get clean
rm -rf /var/lib/apt/lists/*
INNER

chmod +x "$CHROOT/install_godmode.sh"
chroot "$CHROOT" /install_godmode.sh
rm -f "$CHROOT/install_godmode.sh"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Graficky God Mode ako vo Windows 11 a Wi-Fi panel su v $OUT_ISO"