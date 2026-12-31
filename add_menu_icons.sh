#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Zjednotenie PNG ikon do /usr/share/atheros/icons aby 100% existovali
mkdir -p "$CHROOT/usr/share/atheros/icons"

find_icon() {
    local name="$1"
    local dest="$2"
    local found=$(find "$CHROOT/usr/share/icons/Papirus/24x24" "$CHROOT/usr/share/icons/hicolor" -name "*${name}*.png" 2>/dev/null | head -n 1)
    if [ -n "$found" ]; then
        cp -f "$found" "$CHROOT/usr/share/atheros/icons/$dest"
    fi
}

find_icon "firefox" "firefox.png"
find_icon "youtube" "youtube.png"
find_icon "terminal" "terminal.png"
find_icon "folder" "files.png"
find_icon "archiver" "archive.png"
find_icon "log-out" "logout.png"
find_icon "reboot" "reboot.png"
find_icon "shutdown" "shutdown.png"

# Zaloha ak by ikona youtube v teme nebola -> pouzije firefox ikonu
[ ! -f "$CHROOT/usr/share/atheros/icons/youtube.png" ] && cp -f "$CHROOT/usr/share/atheros/icons/firefox.png" "$CHROOT/usr/share/atheros/icons/youtube.png" 2>/dev/null || true

# 2. Aktualizacia menu.xml s ikonami pri kazdej polozke
cat << 'MENUXML' > "$CHROOT/home/user/.config/openbox/menu.xml"
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu xmlns="http://openbox.org">
  <menu id="root-menu" label="AtherOS 1.0">
    <item label="Firefox Browser" icon="/usr/share/atheros/icons/firefox.png">
      <action name="Execute"><command>/usr/local/bin/ather-firefox</command></action>
    </item>
    <item label="YouTube" icon="/usr/share/atheros/icons/youtube.png">
      <action name="Execute"><command>/usr/local/bin/ather-firefox https://youtube.com</command></action>
    </item>
    <item label="AtherShell Terminal" icon="/usr/share/atheros/icons/terminal.png">
      <action name="Execute"><command>lxterminal</command></action>
    </item>
    <item label="AtherFiles Explorer" icon="/usr/share/atheros/icons/files.png">
      <action name="Execute"><command>pcmanfm</command></action>
    </item>
    <item label="Archive Manager" icon="/usr/share/atheros/icons/archive.png">
      <action name="Execute"><command>xarchiver</command></action>
    </item>
    <separator />
    <item label="Log Out" icon="/usr/share/atheros/icons/logout.png">
      <action name="Exit"><prompt>no</prompt></action>
    </item>
    <item label="Restart" icon="/usr/share/atheros/icons/reboot.png">
      <action name="Execute"><command>/usr/local/bin/ather-power reboot</command></action>
    </item>
    <item label="Shut Down" icon="/usr/share/atheros/icons/shutdown.png">
      <action name="Execute"><command>/usr/local/bin/ather-power poweroff</command></action>
    </item>
  </menu>
</openbox_menu>
MENUXML

# 3. Zapnutie zobrazovania ikon v Openbox menu (showIcons = yes)
sed -i 's|<middle>no</middle>|<middle>no</middle>\n    <showIcons>yes</showIcons>|g' "$CHROOT/home/user/.config/openbox/rc.xml"

chown -R 1000:1000 "$CHROOT/home/user/.config"

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Ikony v Start menu su ulozene v $OUT_ISO"