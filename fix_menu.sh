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
apt-get install --reinstall -y jgmenu
apt-get clean
rm -rf /var/lib/apt/lists/*
"

# Vytvorenie nativneho Openbox menu (nikdy nevyhodi I/O error pri stlaceni Win)
cat << 'MENUXML' > "$CHROOT/home/user/.config/openbox/menu.xml"
<?xml version="1.0" encoding="UTF-8"?>
<openbox_menu xmlns="http://openbox.org">
  <menu id="root-menu" label="AtherOS 1.0">
    <item label="Firefox Browser"><action name="Execute"><command>/usr/local/bin/ather-firefox</command></action></item>
    <item label="YouTube"><action name="Execute"><command>/usr/local/bin/ather-firefox https://youtube.com</command></action></item>
    <item label="AtherShell Terminal"><action name="Execute"><command>lxterminal</command></action></item>
    <item label="AtherFiles Explorer"><action name="Execute"><command>pcmanfm</command></action></item>
    <item label="Archive Manager"><action name="Execute"><command>xarchiver</command></action></item>
    <separator />
    <item label="Log Out"><action name="Exit"><prompt>no</prompt></action></item>
    <item label="Restart"><action name="Execute"><command>/usr/local/bin/ather-power reboot</command></action></item>
    <item label="Shut Down"><action name="Execute"><command>/usr/local/bin/ather-power poweroff</command></action></item>
  </menu>
</openbox_menu>
MENUXML

# Prepojenie klavesu Win (Super_L) aj tlacidla AtherOS na spolahlive menu
cat << 'RCXML' > "$CHROOT/home/user/.config/openbox/rc.xml"
<?xml version="1.0" encoding="UTF-8"?>
<openbox_config xmlns="http://openbox.org">
  <keyboard>
    <keybind key="Super_L">
      <action name="ShowMenu"><menu>root-menu</menu></action>
    </keybind>
    <keybind key="A-F4">
      <action name="Close"/>
    </keybind>
  </keyboard>
  <menu>
    <file>/home/user/.config/openbox/menu.xml</file>
  </menu>
  <applications>
    <application class="*"><decor>yes</decor></application>
  </applications>
</openbox_config>
RCXML

sed -i 's|button_lclick_command = jgmenu_run|button_lclick_command = xdotool key Super_L|g' "$CHROOT/home/user/.config/tint2/tint2rc"
chown -R 1000:1000 "$CHROOT/home/user/.config"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Spolahlive Start menu na klaves Win je ulozene v $OUT_ISO"