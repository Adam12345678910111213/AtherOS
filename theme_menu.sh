#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Vytvorenie tmavomodrej temy AtherDark pre menu aj okna
mkdir -p "$CHROOT/usr/share/themes/AtherDark/openbox-3"
cat << 'THEMERC' > "$CHROOT/usr/share/themes/AtherDark/openbox-3/themerc"
menu.border.width: 1
menu.border.color: #334155
menu.overlap.x: -2
menu.title.bg: flat solid
menu.title.bg.color: #1e293b
menu.title.text.color: #38bdf8
menu.title.text.justify: Left
menu.items.bg: flat solid
menu.items.bg.color: #0f172a
menu.items.text.color: #f8fafc
menu.items.active.bg: flat solid
menu.items.active.bg.color: #0284c7
menu.items.active.text.color: #ffffff
menu.separator.color: #334155
menu.separator.width: 1
menu.separator.padding.width: 6
menu.separator.padding.height: 4

window.active.title.bg: flat solid
window.active.title.bg.color: #0f172a
window.active.label.text.color: #f8fafc
window.inactive.title.bg: flat solid
window.inactive.title.bg.color: #1e293b
window.inactive.label.text.color: #94a3b8
border.width: 1
window.active.border.color: #334155
window.inactive.border.color: #1e293b
THEMERC

# 2. Nastavenie pevnej pozicie v lavom dolnom rohu (nad tlacidlom AtherOS) a temy AtherDark
cat << 'RCXML' > "$CHROOT/home/user/.config/openbox/rc.xml"
<?xml version="1.0" encoding="UTF-8"?>
<openbox_config xmlns="http://openbox.org">
  <theme>
    <name>AtherDark</name>
    <titleLayout>NLIMC</titleLayout>
    <keepBorder>yes</keepBorder>
    <font place="MenuHeader"><name>DejaVu Sans</name><size>10</size><weight>Bold</weight></font>
    <font place="MenuItem"><name>DejaVu Sans</name><size>10</size><weight>Normal</weight></font>
  </theme>
  <keyboard>
    <keybind key="Super_L">
      <action name="ShowMenu">
        <menu>root-menu</menu>
        <position>
          <x>4</x>
          <y>-46</y>
        </position>
      </action>
    </keybind>
    <keybind key="A-F4">
      <action name="Close"/>
    </keybind>
  </keyboard>
  <menu>
    <file>/home/user/.config/openbox/menu.xml</file>
    <hideDelay>200</hideDelay>
    <middle>no</middle>
    <submenuShowDelay>100</submenuShowDelay>
  </menu>
  <applications>
    <application class="*"><decor>yes</decor></application>
  </applications>
</openbox_config>
RCXML

chown -R 1000:1000 "$CHROOT/home/user/.config"

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR" -- \
    -find /boot -exec sort_weight 1000 -- \
    -find /live/vmlinuz -exec sort_weight 900 -- \
    -find /live/initrd -exec sort_weight 800 -- \
    -find /live/filesystem.squashfs -exec sort_weight 1 --

echo "HOTOVO! Tmavomodre Start menu v lavom dolnom rohu je ulozene v $OUT_ISO"