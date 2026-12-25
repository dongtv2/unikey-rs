#!/bin/sh
# Build dist/unikey-vi-fonts_<version>_all.deb
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 0755 "$root"
umask 022

install -Dm644 packaging/fonts/52-unikey-vi-fonts.conf \
    "$root/etc/fonts/conf.d/52-unikey-vi-fonts.conf"
install -Dm644 packaging/fonts/99_unikey-vi-fonts.gschema.override \
    "$root/usr/share/glib-2.0/schemas/99_unikey-vi-fonts.gschema.override"
install -Dm755 packaging/fonts/setup-vi-fonts.sh \
    "$root/usr/bin/unikey-fonts-setup"
install -Dm644 packaging/copyright \
    "$root/usr/share/doc/unikey-vi-fonts/copyright"

mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: unikey-vi-fonts
Version: $version
Architecture: all
Maintainer: dongthan <dongthan@localhost>
Section: fonts
Priority: optional
Depends: fontconfig, fonts-noto-core, fonts-noto-mono, fonts-noto-color-emoji
Recommends: unikey-rs
Description: Vietnamese-complete Noto font defaults for Ubuntu/GNOME and Web
 Configures system-wide Fontconfig rules and GNOME schema overrides so that
 Vietnamese diacritics render consistently without mixed-font fallback across
 GNOME UI, Terminal, Snap/Flatpak apps (such as Firefox), and Web browsers.
CONTROL

cat > "$root/DEBIAN/conffiles" <<'CONFFILES'
/etc/fonts/conf.d/52-unikey-vi-fonts.conf
CONFFILES

cat > "$root/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
    if command -v glib-compile-schemas >/dev/null 2>&1 && [ -d /usr/share/glib-2.0/schemas ]; then
        glib-compile-schemas /usr/share/glib-2.0/schemas || true
    fi
    if command -v fc-cache >/dev/null 2>&1; then
        fc-cache -f || true
    fi
    echo "unikey-vi-fonts: system-wide Vietnamese Noto fonts configured."
    echo "unikey-vi-fonts: restart Firefox/open apps, or run 'unikey-fonts-setup --check' to verify."
fi
POSTINST
chmod 0755 "$root/DEBIAN/postinst"

cat > "$root/DEBIAN/postrm" <<'POSTRM'
#!/bin/sh
set -e
if [ "$1" = remove ] || [ "$1" = purge ]; then
    if command -v glib-compile-schemas >/dev/null 2>&1 && [ -d /usr/share/glib-2.0/schemas ]; then
        glib-compile-schemas /usr/share/glib-2.0/schemas || true
    fi
    if command -v fc-cache >/dev/null 2>&1; then
        fc-cache -f || true
    fi
fi
POSTRM
chmod 0755 "$root/DEBIAN/postrm"

dpkg-deb --root-owner-group --build "$root" "dist/unikey-vi-fonts_${version}_all.deb"
