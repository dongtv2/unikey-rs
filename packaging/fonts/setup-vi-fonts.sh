#!/usr/bin/env bash
# Standalone Vietnamese system font setup for Ubuntu / GNOME (Unikey-RS companion).
# Configures Vietnamese-complete Noto fonts across GNOME UI, Terminal, Snap/Flatpak, and Web CSS.
set -euo pipefail

SYS_CONF="/etc/fonts/conf.d/52-unikey-vi-fonts.conf"
USER_CONF="${XDG_CONFIG_HOME:-$HOME/.config}/fontconfig/fonts.conf"
STATE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/unikey-rs"
STATE_FILE="$STATE_DIR/previous-fonts"
MARKER="<!-- unikey-vi-fonts:"
REQUIRED_PKGS=(fonts-noto-core fonts-noto-mono fonts-noto-color-emoji)

usage() {
    cat <<'EOF'
Usage: setup-vi-fonts.sh [OPTION]

Sync Vietnamese-complete Noto fonts across Ubuntu/GNOME, Snap/Flatpak, and Web browsers.

Options:
  --install     Install missing Noto packages, sync system-wide Fontconfig (/etc/fonts/conf.d/),
                configure GNOME fonts, and refresh caches (default).
  --user-only   Configure only the current user (~/.config/fontconfig/fonts.conf + gsettings),
                without sudo.
  --check       Verify active GNOME fonts, Fontconfig resolution, and Vietnamese glyph coverage.
  --uninstall   Remove Unikey-RS fontconfig files and restore previous GNOME font settings.
  -h, --help    Show this help message.
EOF
}

emit_fontconfig() {
    cat <<'XML'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<!-- unikey-vi-fonts: Vietnamese-complete Noto font defaults for OS, Snap/Flatpak & Web -->
<fontconfig>
  <!-- 1. Generic families: prioritize Vietnamese-complete Noto fonts -->
  <alias>
    <family>sans-serif</family>
    <prefer>
      <family>Noto Sans</family>
      <family>Noto Color Emoji</family>
    </prefer>
  </alias>

  <alias>
    <family>system-ui</family>
    <prefer>
      <family>Noto Sans</family>
      <family>Noto Color Emoji</family>
    </prefer>
  </alias>

  <alias>
    <family>serif</family>
    <prefer>
      <family>Noto Serif</family>
      <family>Noto Color Emoji</family>
    </prefer>
  </alias>

  <alias>
    <family>monospace</family>
    <prefer>
      <family>Noto Sans Mono</family>
      <family>Noto Color Emoji</family>
    </prefer>
  </alias>

  <!-- 2. Replace fonts that lack Vietnamese diacritics commonly used by OS & Web CSS -->
  <match target="pattern">
    <test name="family" qual="any"><string>Helvetica</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Nimbus Sans</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Trebuchet MS</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Georgia</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Serif</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Nimbus Roman</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Serif</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Ubuntu Sans</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Ubuntu</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Ubuntu Sans Mono</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Ubuntu Mono</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>DejaVu Sans Mono</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>

  <!-- 3. Map common macOS monospace web CSS families to Noto Sans Mono -->
  <match target="pattern">
    <test name="family" qual="any"><string>Menlo</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>Monaco</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>

  <match target="pattern">
    <test name="family" qual="any"><string>SF Mono</string></test>
    <edit name="family" mode="assign" binding="same"><string>Noto Sans Mono</string></edit>
  </match>
</fontconfig>
XML
}

run_as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    else
        sudo "$@"
    fi
}

ensure_noto_packages() {
    if ! command -v dpkg-query >/dev/null 2>&1; then
        echo "Warning: dpkg-query not found; skipping automatic Noto font package install." >&2
        return 0
    fi

    local missing=()
    local pkg
    for pkg in "${REQUIRED_PKGS[@]}"; do
        if ! dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null | grep -q "install ok installed"; then
            missing+=("$pkg")
        fi
    done

    if [ "${#missing[@]}" -gt 0 ]; then
        echo "==> Installing missing Noto font packages: ${missing[*]}"
        run_as_root apt-get update -qq
        run_as_root apt-get install -y "${missing[@]}"
    else
        echo "==> Required Noto font packages are already installed."
    fi
}

has_gsettings_desktop() {
    [ "$(id -u)" -ne 0 ] && command -v gsettings >/dev/null 2>&1 && \
        gsettings list-schemas 2>/dev/null | grep -qx 'org.gnome.desktop.interface'
}

apply_gnome_fonts() {
    if ! has_gsettings_desktop; then
        echo "==> Skipping GNOME gsettings (not running as a GNOME desktop user)."
        return 0
    fi

    mkdir -p "$STATE_DIR"
    if [ ! -e "$STATE_FILE" ]; then
        {
            printf 'font-name=%s\n' "$(gsettings get org.gnome.desktop.interface font-name)"
            printf 'document-font-name=%s\n' "$(gsettings get org.gnome.desktop.interface document-font-name)"
            printf 'monospace-font-name=%s\n' "$(gsettings get org.gnome.desktop.interface monospace-font-name)"
            printf 'font-antialiasing=%s\n' "$(gsettings get org.gnome.desktop.interface font-antialiasing)"
            printf 'font-hinting=%s\n' "$(gsettings get org.gnome.desktop.interface font-hinting)"
            if gsettings list-schemas 2>/dev/null | grep -qx 'org.gnome.desktop.wm.preferences'; then
                printf 'titlebar-font=%s\n' "$(gsettings get org.gnome.desktop.wm.preferences titlebar-font)"
            fi
        } > "$STATE_FILE"
    fi

    echo "==> Configuring GNOME desktop fonts..."
    gsettings set org.gnome.desktop.interface font-name 'Noto Sans 11'
    gsettings set org.gnome.desktop.interface document-font-name 'Noto Sans 11'
    gsettings set org.gnome.desktop.interface monospace-font-name 'Noto Sans Mono 11'
    gsettings set org.gnome.desktop.interface font-antialiasing 'rgba'
    gsettings set org.gnome.desktop.interface font-hinting 'slight'
    if gsettings list-schemas 2>/dev/null | grep -qx 'org.gnome.desktop.wm.preferences'; then
        gsettings set org.gnome.desktop.wm.preferences titlebar-font 'Noto Sans Bold 11'
    fi
}

restore_gnome_fonts() {
    if ! has_gsettings_desktop; then
        return 0
    fi

    if [ -s "$STATE_FILE" ]; then
        echo "==> Restoring previous GNOME font settings..."
        while IFS='=' read -r key val; do
            case "$key" in
                font-name|document-font-name|monospace-font-name|font-antialiasing|font-hinting)
                    gsettings set org.gnome.desktop.interface "$key" "$val" || true
                    ;;
                titlebar-font)
                    gsettings set org.gnome.desktop.wm.preferences titlebar-font "$val" || true
                    ;;
            esac
        done < "$STATE_FILE"
        rm -f "$STATE_FILE"
    else
        echo "==> Resetting GNOME font settings to schema defaults..."
        for key in font-name document-font-name monospace-font-name font-antialiasing font-hinting; do
            gsettings reset org.gnome.desktop.interface "$key" || true
        done
        if gsettings list-schemas 2>/dev/null | grep -qx 'org.gnome.desktop.wm.preferences'; then
            gsettings reset org.gnome.desktop.wm.preferences titlebar-font || true
        fi
    fi
}

clear_snap_font_caches() {
    local target_home="$HOME"
    if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ]; then
        target_home="$(getent passwd "$SUDO_USER" | cut -d: -f6 || echo "$HOME")"
    fi
    if [ -d "$target_home/snap" ]; then
        rm -rf "$target_home"/snap/*/common/.cache/fontconfig "$target_home"/snap/*/*/.cache/fontconfig 2>/dev/null || true
    fi
}

do_install_system() {
    ensure_noto_packages

    echo "==> Installing system-wide Fontconfig rule to $SYS_CONF..."
    local tmp
    tmp="$(mktemp)"
    trap 'rm -f "$tmp"' RETURN
    emit_fontconfig > "$tmp"
    run_as_root install -Dm644 "$tmp" "$SYS_CONF"

    apply_gnome_fonts

    echo "==> Rebuilding Fontconfig caches..."
    run_as_root fc-cache -f
    [ "$(id -u)" -ne 0 ] && fc-cache -f
    clear_snap_font_caches

    echo "==> Done! Restart open browsers/apps (e.g., Firefox) to pick up the new font config."
    do_check
}

do_install_user() {
    echo "==> Installing user Fontconfig rule to $USER_CONF..."
    mkdir -p "$(dirname "$USER_CONF")"
    if [ -f "$USER_CONF" ] && ! grep -qF "$MARKER" "$USER_CONF"; then
        cp "$USER_CONF" "${USER_CONF}.bak"
        echo "    Backed up existing config to ${USER_CONF}.bak"
    fi
    emit_fontconfig > "$USER_CONF"

    apply_gnome_fonts

    echo "==> Rebuilding user Fontconfig cache..."
    fc-cache -f
    clear_snap_font_caches

    echo "==> Done! Note: Snap apps (e.g., Firefox) and GDM require --install (system-wide)."
    do_check
}

do_uninstall() {
    if [ -f "$SYS_CONF" ]; then
        echo "==> Removing $SYS_CONF..."
        run_as_root rm -f "$SYS_CONF"
        run_as_root fc-cache -f
    fi

    if [ -f "$USER_CONF" ] && grep -qF "$MARKER" "$USER_CONF"; then
        echo "==> Removing managed $USER_CONF..."
        rm -f "$USER_CONF"
        if [ -f "${USER_CONF}.bak" ]; then
            mv "${USER_CONF}.bak" "$USER_CONF"
            echo "    Restored backup from ${USER_CONF}.bak"
        fi
    fi

    restore_gnome_fonts
    [ "$(id -u)" -ne 0 ] && fc-cache -f
    clear_snap_font_caches
    echo "==> Uninstalled Vietnamese font overrides."
}

do_check() {
    echo ""
    echo "=== Fontconfig & Vietnamese Coverage Check ==="
    if has_gsettings_desktop; then
        echo "GNOME font-name:           $(gsettings get org.gnome.desktop.interface font-name)"
        echo "GNOME document-font-name:  $(gsettings get org.gnome.desktop.interface document-font-name)"
        echo "GNOME monospace-font-name: $(gsettings get org.gnome.desktop.interface monospace-font-name)"
        if gsettings list-schemas 2>/dev/null | grep -qx 'org.gnome.desktop.wm.preferences'; then
            echo "GNOME titlebar-font:       $(gsettings get org.gnome.desktop.wm.preferences titlebar-font)"
        fi
    fi

    if command -v python3 >/dev/null 2>&1; then
        python3 - <<'PY'
import subprocess

chars = "áàảãạăắằẳẵặâấầẩẫậéèẻẽẹêếềểễệíìỉĩịóòỏõọôốồổỗộơớờởỡợúùủũụưứừửữựýỳỷỹỵđĐ"
fams = [
    "sans-serif", "serif", "monospace", "system-ui",
    "Ubuntu Sans", "Ubuntu Sans Mono", "DejaVu Sans Mono",
    "Helvetica", "Georgia", "Trebuchet MS", "Segoe UI", "Menlo", "Consolas",
]
bad = 0
for fam in fams:
    out = subprocess.check_output(
        ["fc-match", "-f", "%{file}|%{family}|%{charset}\n", "--", fam],
        text=True,
    ).strip()
    path, real_fam, cs = out.split("|", 2)
    present = set()
    for token in cs.split():
        if "-" in token:
            a, b = token.split("-", 1)
            present.update(range(int(a, 16), int(b, 16) + 1))
        else:
            present.add(int(token, 16))
    missing = [c for c in chars if ord(c) not in present]
    if missing:
        bad += 1
    status = "OK" if not missing else f"MISSING {len(missing)}/{len(chars)}"
    print(f"  {fam:18s} -> {real_fam:18s} [{status}]")
if bad:
    raise SystemExit(1)
PY
    else
        for fam in sans-serif serif monospace system-ui "Ubuntu Sans" Helvetica Georgia; do
            printf "  %-18s -> %s\n" "$fam" "$(fc-match -- "$fam")"
        done
    fi
}

case "${1:---install}" in
    --install)   do_install_system ;;
    --user-only) do_install_user ;;
    --check)     do_check ;;
    --uninstall) do_uninstall ;;
    -h|--help)   usage ;;
    *)
        echo "Unknown option: $1" >&2
        usage >&2
        exit 2
        ;;
esac
