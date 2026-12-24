#!/bin/sh
# Build dist/unikey-rs_<version>_<arch>.deb
set -eu
cd "$(dirname "$0")/.."
# Keep the builder's home directory out of the binary (later prefixes win).
export RUSTFLAGS="--remap-path-prefix=$HOME=/home --remap-path-prefix=$PWD=/src"
cargo build --release --locked

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(dpkg --print-architecture)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 0755 "$root"
umask 022

install -Dm755 target/release/unikey-daemon "$root/usr/bin/unikey-daemon"
strip "$root/usr/bin/unikey-daemon"
install -Dm755 packaging/unikey-setup "$root/usr/bin/unikey-setup"
sed 's|%h/.local/bin/|/usr/bin/|' packaging/unikey-daemon.service > "$root/service"
install -Dm644 "$root/service" "$root/usr/lib/systemd/user/unikey-daemon.service"
rm "$root/service"
# Below 73, so that the `uaccess` tag is still applied.
install -Dm644 packaging/99-unikey-uinput.rules "$root/usr/lib/udev/rules.d/60-unikey-uinput.rules"
install -Dm644 packaging/xkb/symbols/unikeyvn "$root/usr/share/unikey-rs/xkb/symbols/unikeyvn"
install -Dm644 packaging/xkb/rules/evdev.xml "$root/usr/share/unikey-rs/xkb/rules/evdev.xml"
install -Dm644 packaging/copyright "$root/usr/share/doc/unikey-rs/copyright"
install -Dm644 README.md "$root/usr/share/doc/unikey-rs/README.md"
# Notices required by the licenses of the statically linked Rust crates.
packaging/third-party-licenses.py > "$root/third-party"
install -Dm644 "$root/third-party" "$root/usr/share/doc/unikey-rs/THIRD-PARTY-LICENSES"
rm "$root/third-party"
echo uinput > "$root/modules"
install -Dm644 "$root/modules" "$root/usr/lib/modules-load.d/unikey-rs.conf"
rm "$root/modules"

# The oldest glibc this binary can run on.
glibc=$(objdump -T target/release/unikey-daemon | grep -o 'GLIBC_[0-9.]*' | cut -d_ -f2 | sort -V | tail -1)

mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: unikey-rs
Version: $version
Architecture: $arch
Maintainer: dongthan <dongthan@localhost>
Section: utils
Priority: optional
Depends: libc6 (>= $glibc), libgcc-s1, libglib2.0-bin, libnotify-bin, xkb-data, udev
Recommends: gnome-shell-extension-appindicator
Suggests: wl-clipboard
Description: Vietnamese Telex/VNI input for GNOME on Wayland
 Keyboard daemon (evdev and uinput) with its own XKB layout, working in both
 terminals and graphical applications. US keyboard layout only.
 Run "unikey-setup enable" after installing.
CONTROL
cat > "$root/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
    modprobe uinput 2>/dev/null || true
    udevadm control --reload 2>/dev/null || true
    udevadm trigger --name-match=uinput 2>/dev/null || true
    echo "unikey-rs: each user now runs 'unikey-setup enable'."
fi
POSTINST
chmod 0755 "$root/DEBIAN/postinst"
dpkg-deb --root-owner-group --build "$root" "dist/unikey-rs_${version}_${arch}.deb"
