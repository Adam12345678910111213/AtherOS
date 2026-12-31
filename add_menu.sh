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

cat << 'INNER' > "$CHROOT/install_menu.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

apt-get update
apt-get install -y jgmenu xcape

mkdir -p /home/user/.config/jgmenu /home/user/.config/openbox

cat << 'JGMENURC' > /home/user/.config/jgmenu/jgmenurc
tint2_look = 0
menu_width = 240
menu_padding_top = 8
menu_padding_right = 8
menu_padding_bottom = 8
menu_padding_left = 8
menu_radius = 8
menu_border = 1
item_height = 32
font = DejaVu Sans 10
color_menu_bg = #0f172a 95
color_menu_border = #334155 100
color_norm_fg = #f8fafc 100
color_sel_bg = #0284c7 100
color_sel_fg = #ffffff 100
color_sep_fg = #334155 100
JGMENURC

cat << 'PREPEND' > /home/user/.config/jgmenu/prepend.csv
AtherOS 1.0,^sep()
Firefox Browser,firefox-esr,firefox-esr
YouTube,firefox-esr https://www.youtube.com,firefox-esr
AtherShell Terminal,lxterminal,utilities-terminal
AtherFiles Explorer,pcmanfm,system-file-manager
Volume Control,pavucontrol,multimedia-volume-control
System,^sep()
Log Out,openbox --exit,system-log-out
Restart,systemctl reboot,system-reboot
Shut Down,systemctl poweroff,system-shutdown
PREPEND

cat << 'RCXML' > /home/user/.config/openbox/rc.xml
<?xml version="1.0" encoding="UTF-8"?>
<openbox_config xmlns="http://openbox.org">
  <keyboard>
    <keybind key="Super_L">
      <action name="Execute"><command>jgmenu_run</command></action>
    </keybind>
    <keybind key="A-F4">
      <action name="Close"/>
    </keybind>
  </keyboard>
  <applications>
    <application class="*"><decor>yes</decor></application>
  </applications>
</openbox_config>
RCXML

cat << 'AUTOSTART' > /home/user/.config/openbox/autostart
pulseaudio --start &
nm-applet &
xcape -e 'Super_L=Super_L' &
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
pcmanfm --desktop &
firefox-esr https://www.youtube.com &
AUTOSTART

sed -i 's/panel_items = LTSC/panel_items = PLTSC/' /home/user/.config/tint2/tint2rc
if ! grep -q "button_lclick_command = jgmenu_run" /home/user/.config/tint2/tint2rc; then
cat << 'TINTBTN' >> /home/user/.config/tint2/tint2rc

button = new
button_text = AtherOS
button_font = DejaVu Sans Bold 10
button_font_color = #38bdf8 100
button_padding = 10 4
button_lclick_command = jgmenu_run
TINTBTN
fi

chown -R 1000:1000 /home/user/.config
apt-get clean
INNER

chmod +x "$CHROOT/install_menu.sh"
chroot "$CHROOT" /install_menu.sh
rm -f "$CHROOT/install_menu.sh"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! AtherOS.iso je aktualizovane na ploche!"