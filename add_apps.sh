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

cat << 'INNER' > "$CHROOT/install_apps.sh"
#!/bin/bash
set -e
export DEBIAN_FRONTEND=noninteractive

# Povolenie 32-bit architektury pre spustanie klasickych Windows .exe programov
dpkg --add-architecture i386
apt-get update

# Instalacia nastrojov pre ZIP/7Z archivy + Wine pre .exe programy
apt-get install -y --no-install-recommends \
    unzip \
    zip \
    p7zip-full \
    xarchiver \
    wine \
    wine64 \
    wine32:i386 \
    libwine:i386

# Registracia asociacie aby sa .exe subory otvarali priamo dvojklikom cez Wine
mkdir -p /home/user/.local/share/applications /home/user/.config
cat << 'WINEDESK' > /home/user/.local/share/applications/wine-exe.desktop
[Desktop Entry]
Type=Application
Name=Wine Windows Program Loader
Exec=wine %f
MimeType=application/x-ms-dos-executable;application/x-msi;application/x-msdownload;
NoDisplay=true
WINEDESK

cat << 'MIMEAPPS' > /home/user/.config/mimeapps.list
[Default Applications]
application/x-ms-dos-executable=wine-exe.desktop
application/x-msdownload=wine-exe.desktop
application/zip=xarchiver.desktop
application/x-7z-compressed=xarchiver.desktop
MIMEAPPS

# Pridanie Archive Managera do Start menu
if ! grep -q "Archive Manager" /home/user/.config/jgmenu/prepend.csv; then
    sed -i '/AtherFiles Explorer/a Archive Manager,xarchiver,utilities-file-archiver' /home/user/.config/jgmenu/prepend.csv
fi

chown -R 1000:1000 /home/user/.local /home/user/.config

apt-get clean
rm -rf /var/lib/apt/lists/*
INNER

chmod +x "$CHROOT/install_apps.sh"
chroot "$CHROOT" /install_apps.sh
rm -f "$CHROOT/install_apps.sh"

cleanup

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Podpora ZIP/7Z aj Windows .exe (Wine) je pridana do $OUT_ISO"