#!/bin/bash
set -e

CHROOT="/root/atheros_iso_build/chroot"
ISO_DIR="/root/atheros_iso_build/iso"
OUT_ISO="/mnt/c/users/adamu/Desktop/AtherOS.iso"

# 1. Vypnutie otazky "Execute" pri klikani na ikony na ploche (quick_exec=1)
mkdir -p "$CHROOT/home/user/.config/libfm"
printf "[config]\nquick_exec=1\n" > "$CHROOT/home/user/.config/libfm/libfm.conf"

# 2. Bezpecny spustac Firefoxu (vycisti zamknuty profil pred kazdym spustenim)
cat << 'WRAPPER' > "$CHROOT/usr/local/bin/ather-firefox"
#!/bin/bash
pkill -9 -f firefox-esr 2>/dev/null || true
sleep 0.2
rm -f /home/user/.mozilla/firefox/*.default*/.parentlock /home/user/.mozilla/firefox/*.default*/parent.lock 2>/dev/null || true
exec /usr/bin/firefox-esr "$@"
WRAPPER
chmod +x "$CHROOT/usr/local/bin/ather-firefox"

# 3. Prepojenie ikon a Start menu na bezpecny spustac
sed -i 's|Exec=firefox-esr|Exec=/usr/local/bin/ather-firefox|g' "$CHROOT/home/user/Desktop/Firefox.desktop"
sed -i 's|Exec=firefox-esr|Exec=/usr/local/bin/ather-firefox|g' "$CHROOT/home/user/Desktop/YouTube.desktop"
sed -i 's|,firefox-esr,|,ather-firefox,|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"
sed -i 's|,firefox-esr https://youtube.com,|,ather-firefox https://youtube.com,|g' "$CHROOT/home/user/.config/jgmenu/prepend.csv"

chown -R 1000:1000 "$CHROOT/home/user/.config" "$CHROOT/home/user/Desktop"

mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" -comp zstd -noappend
grub-mkrescue -o "$OUT_ISO" "$ISO_DIR"
echo "HOTOVO! Ikony bez otazky Execute aj stabilny Firefox su ulozene v $OUT_ISO"