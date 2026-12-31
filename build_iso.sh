#!/bin/bash
set -e

echo "=== [1/6] Instalacia nastrojov v Debiane ==="
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y debootstrap squashfs-tools xorriso grub-pc-bin grub-efi-amd64-bin mtools python3 python3-pil

WORK="/root/atheros_iso_build"
CHROOT="$WORK/chroot"
ISO_DIR="$WORK/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

rm -rf "$WORK"
mkdir -p "$CHROOT" "$ISO_DIR/live" "$ISO_DIR/boot/grub"

echo "=== [2/6] Stahovanie zakladneho 64-bitoveho systemu (Debian Bookworm) ==="
debootstrap --arch=amd64 trixie "$CHROOT" http://deb.debian.org/debian

mount --bind /dev "$CHROOT/dev"
mount --bind /dev/pts "$CHROOT/dev/pts"
mount -t proc proc "$CHROOT/proc"
mount -t sysfs sysfs "$CHROOT/sys"

cleanup() {
    umount -lf "$CHROOT/dev/pts" 2>/dev/null || true
    umount -lf "$CHROOT/dev" 2>/dev/null || true
    umount -lf "$CHROOT/proc" 2>/dev/null || true
    umount -lf "$CHROOT/sys" 2>/dev/null || true
}
trap cleanup EXIT

echo "=== [3/6] Instalacia Linux jadra, Firefoxu, Xorg a AtherUI ==="
cat << 'EOF' > "$CHROOT/setup_inner.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

echo "atheros" > /etc/hostname
cat << 'HOSTS' > /etc/hosts
127.0.0.1 localhost
127.0.1.1 atheros
HOSTS

apt-get update
apt-get install -y --no-install-recommends \
    linux-image-amd64 live-boot systemd-sysv \
    xorg xinit openbox tint2 pcmanfm lxterminal \
    firefox-esr network-manager wireless-tools \
    feh dbus-x11 pulseaudio pavucontrol \
    fonts-dejavu-core papirus-icon-theme sudo

# Vytvorenie pouzivatela 'user' s automatickym prihlasenim
useradd -m -s /bin/bash -G sudo user
echo "user:atheros" | chpasswd
echo "user ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers

mkdir -p /etc/systemd/system/getty@tty1.service.d
cat << 'AUTOLOGIN' > /etc/systemd/system/getty@tty1.service.d/override.conf
[Service]
ExecStart=
ExecStart=-/sbin/agetty --autologin user --noclear %I $TERM
AUTOLOGIN

# Automaticky start grafickeho rozhrania Xorg pri prihlaseni
cat << 'BASHRC' >> /home/user/.bashrc
if [ -z "$DISPLAY" ] && [ "$(tty)" = "/dev/tty1" ]; then
    exec startx
fi
BASHRC

# Konfiguracia Openbox + Tint2 + Desktop ikon pre AtherOS
mkdir -p /home/user/.config/openbox /home/user/.config/tint2 /home/user/Desktop /usr/share/atheros

cat << 'OPENBOX' > /home/user/.config/openbox/autostart
feh --bg-fill /usr/share/atheros/wallpaper.png &
tint2 &
pcmanfm --desktop &
firefox-esr https://youtube.com &
OPENBOX

# Tmavomodry moderny taskbar Tint2 v style AtherOS
cat << 'TINT2' > /home/user/.config/tint2/tint2rc
rounded = 6
border_width = 1
background_color = #0f172a 95
border_color = #334155 100

panel_items = LTSC
panel_size = 100% 42
panel_margin = 0 0
panel_padding = 8 4 8
panel_background_id = 1
panel_position = bottom center horizontal
panel_layer = top

launcher_padding = 6 4 6
launcher_background_id = 0
launcher_icon_size = 24
launcher_item_app = /usr/share/applications/firefox-esr.desktop
launcher_item_app = /usr/share/applications/lxterminal.desktop
launcher_item_app = /usr/share/applications/pcmanfm.desktop

taskbar_mode = single_desktop
taskbar_padding = 4 2 4
task_text = 1
task_centered = 1
task_font = DejaVu Sans 9
task_font_color = #f8fafc 100

time1_format = %H:%M
time1_font = DejaVu Sans Bold 10
clock_font_color = #e2e8f0 100
clock_padding = 10 4
TINT2

# Ikony na pracovnej ploche
cat << 'ICON_FF' > /home/user/Desktop/Firefox.desktop
[Desktop Entry]
Type=Application
Name=Firefox Browser
Exec=firefox-esr
Icon=firefox-esr
Terminal=false
ICON_FF

cat << 'ICON_YT' > /home/user/Desktop/YouTube.desktop
[Desktop Entry]
Type=Application
Name=YouTube
Exec=firefox-esr https://youtube.com
Icon=firefox-esr
Terminal=false
ICON_YT

cat << 'ICON_TERM' > /home/user/Desktop/Terminal.desktop
[Desktop Entry]
Type=Application
Name=AtherShell
Exec=lxterminal
Icon=utilities-terminal
Terminal=false
ICON_TERM

cat << 'ICON_FILES' > /home/user/Desktop/Files.desktop
[Desktop Entry]
Type=Application
Name=AtherFiles
Exec=pcmanfm
Icon=system-file-manager
Terminal=false
ICON_FILES

chmod +x /home/user/Desktop/*.desktop
chown -R user:user /home/user

apt-get clean
rm -rf /var/lib/apt/lists/*
EOF

chmod +x "$CHROOT/setup_inner.sh"
chroot "$CHROOT" /setup_inner.sh
rm -f "$CHROOT/setup_inner.sh"

echo "=== [4/6] Generovanie tapety AtherOS s logom ==="
python3 - << 'PYEOF'
from PIL import Image, ImageDraw

w, h = 1280, 800
img = Image.new("RGB", (w, h), (12, 24, 52))
draw = ImageDraw.Draw(img)

# Jemny radialny prechod pozadia
cx, cy = w // 2, h // 2
for r in range(500, 0, -5):
    boost = int((500 - r) / 10)
    col = (12 + boost // 3, 24 + boost // 2, 52 + boost)
    draw.ellipse((cx - r * 1.4, cy - r, cx + r * 1.4, cy + r), fill=col)

# Logo AtherOS (stylizovane A v strede)
pts_outer = [(cx, cy - 80), (cx - 70, cy + 60), (cx - 42, cy + 60), (cx, cy - 25), (cx + 42, cy + 60), (cx + 70, cy + 60)]
draw.polygon(pts_outer, fill=(30, 58, 110))
pts_inner = [(cx, cy - 5), (cx - 24, cy + 38), (cx + 24, cy + 38)]
draw.polygon(pts_inner, fill=(56, 189, 248))

img.save("/root/atheros_iso_build/chroot/usr/share/atheros/wallpaper.png")
PYEOF

cleanup

echo "=== [5/6] Vytvaranie SquashFS a kopirovanie jadra ==="
cp "$CHROOT"/boot/vmlinuz-* "$ISO_DIR/live/vmlinuz"
cp "$CHROOT"/boot/initrd.img-* "$ISO_DIR/live/initrd"
mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp xz -b 1M

cat << 'GRUBCFG' > "$ISO_DIR/boot/grub/grub.cfg"
set default="0"
set timeout=3

menuentry "AtherOS 1.0 Desktop (Live + Firefox)" {
    linux /live/vmlinuz boot=live components quiet splash
    initrd /live/initrd
}
GRUBCFG

echo "=== [6/6] Generovanie bootovatelneho AtherOS.iso ==="
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Obraz systemu je ulozeny na ploche: $OUT_ISO"