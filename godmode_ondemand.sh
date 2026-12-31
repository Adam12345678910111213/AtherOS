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

cat << 'INNER' > "$CHROOT/install_godmode_ondemand.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

apt-get update
apt-get install -y --no-install-recommends \
    network-manager-gnome \
    polkitd \
    pkexec \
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

# Odblokovanie Wi-Fi pri starte
cat << 'UNBLOCK' > /usr/local/bin/ather-wifi-init
#!/bin/bash
sudo rfkill unblock all 2>/dev/null || true
sudo systemctl restart NetworkManager 2>/dev/null || true
UNBLOCK
chmod +x /usr/local/bin/ather-wifi-init

# Zapnutie systemovej listy (System Tray 'S') v tint2 pre ikonu Wi-Fi
sed -i 's/panel_items = PLTSC/panel_items = PLTSSC/' /home/user/.config/tint2/tint2rc || true
if ! grep -q "systray_padding" /home/user/.config/tint2/tint2rc; then
cat << 'SYSTRAY' >> /home/user/.config/tint2/tint2rc

systray_padding = 4 2 4
systray_background_id = 0
systray_sort = ascending
systray_icon_size = 20
SYSTRAY
fi

# Odstranenie God Mode z predvolenej plochy a Start menu (bude len na vyziadanie)
rm -rf "/home/user/Desktop/God Mode" /home/user/Desktop/GodMode.desktop
sed -i '/God Mode/d' /home/user/.config/openbox/menu.xml

# Skript, ktory naplni a otvori God Mode iba ked ho pouzivatel aktivuje
cat << 'ACTIVATE' > /usr/local/bin/godmode
#!/bin/bash
TARGET_DIR="${1:-/home/user/Desktop/God Mode}"
mkdir -p "$TARGET_DIR"

cat << 'EOF' > "$TARGET_DIR/01_WiFi_and_Network.desktop"
[Desktop Entry]
Type=Application
Name=Wi-Fi & Network Connections
Exec=nm-connection-editor
Icon=network-wireless
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/02_Sound_Mixer.desktop"
[Desktop Entry]
Type=Application
Name=Sound & Volume Control
Exec=pavucontrol
Icon=multimedia-volume-control
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/03_Display_Resolution.desktop"
[Desktop Entry]
Type=Application
Name=Display & Screen Resolution
Exec=arandr
Icon=video-display
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/04_Appearance_Themes.desktop"
[Desktop Entry]
Type=Application
Name=Themes, Icons & Fonts
Exec=lxappearance
Icon=preferences-desktop-theme
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/05_Disk_Manager.desktop"
[Desktop Entry]
Type=Application
Name=Disk & Partition Manager (GParted)
Exec=sudo gparted
Icon=drive-harddisk
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/06_Task_Manager.desktop"
[Desktop Entry]
Type=Application
Name=Task Manager & CPU Monitor
Exec=lxterminal -e htop
Icon=utilities-system-monitor
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/07_Enable_USB_Save.desktop"
[Desktop Entry]
Type=Application
Name=Enable USB Persistence (Save Data)
Exec=lxterminal -e /usr/local/bin/ather-persist-setup
Icon=media-flash
Terminal=false
EOF

cat << 'EOF' > "$TARGET_DIR/08_Root_Terminal.desktop"
[Desktop Entry]
Type=Application
Name=Administrator Root Terminal
Exec=lxterminal -e sudo bash
Icon=utilities-terminal
Terminal=false
EOF

chmod +x "$TARGET_DIR"/*.desktop
pcmanfm "$TARGET_DIR" &
ACTIVATE
chmod +x /usr/local/bin/godmode

# Sledovac plochy na pozadi: ak pouzivatel vytvori priecinok GodMode.{ED7BA470-8E54-465E-825C-99712043E01C} alebo GodMode, aktivuje ho!
cat << 'WATCHER' > /usr/local/bin/ather-godmode-watcher
#!/bin/bash
while true; do
    for d in "/home/user/Desktop/GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}" "/home/user/Desktop/GodMode"; do
        if [ -d "$d" ] && [ ! -f "$d/01_WiFi_and_Network.desktop" ]; then
            mv "$d" "/home/user/Desktop/God Mode" 2>/dev/null || true
            /usr/local/bin/godmode "/home/user/Desktop/God Mode"
        fi
    done
    sleep 2
done
WATCHER
chmod +x /usr/local/bin/ather-godmode-watcher

# Pridanie klavesovej skratky Win + G v Openboxe
if ! grep -q "W-g" /home/user/.config/openbox/rc.xml; then
    sed -i 's|<keyboard>|<keyboard>\n    <keybind key="W-g"><action name="Execute"><command>/usr/local/bin/godmode</command></action></keybind>|' /home/user/.config/openbox/rc.xml
fi

# Aktualizacia autostartu
cat << 'AUTOSTART' > /home/user/.config/openbox/autostart
/usr/local/bin/ather-wifi-init &
/usr/local/bin/ather-godmode-watcher &
pulseaudio --start &
nm-applet &
xcape -e 'Super_L=Super_L' &
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
pcmanfm --desktop &
AUTOSTART

chown -R 1000:1000 /home/user/.config /home/user/Desktop
apt-get clean
rm -rf /var/lib/apt/lists/*
INNER

chmod +x "$CHROOT/install_godmode_ondemand.sh"
chroot "$CHROOT" /install_godmode_ondemand.sh
rm -f "$CHROOT/install_godmode_ondemand.sh"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! AtherOS.iso ma skryty God Mode na vyziadanie."