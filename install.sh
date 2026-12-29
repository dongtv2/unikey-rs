#!/usr/bin/env bash
# Unikey-RS installer for macOS and Ubuntu/Debian.
#
#   curl -fsSL https://raw.githubusercontent.com/dongtv2/unikey-rs/main/install.sh | bash
#
# Options (pass after `bash -s --`):
#   --uninstall   remove what this script installed
#   --dry-run     download and verify only, change nothing
#
# Every download is checked against the SHA256SUMS file of the same release.
set -euo pipefail

REPO="dongtv2/unikey-rs"
API="https://api.github.com/repos/$REPO/releases"
DRY_RUN=0
UNINSTALL=0

for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help) sed -n '2,11p' "$0" 2>/dev/null || true; exit 0 ;;
    *) echo "Tuỳ chọn không hợp lệ: $arg" >&2; exit 2 ;;
  esac
done

say()  { printf '\033[1;32m==>\033[0m %s\n' "$*" >&2; }
warn() { printf '\033[1;33mwarning:\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }
run()  { if [ "$DRY_RUN" = 1 ]; then echo "[dry-run] $*"; else "$@"; fi; }

need() { command -v "$1" >/dev/null 2>&1 || die "Thiếu lệnh '$1'."; }
need curl

OS="${UNIKEY_OS:-$(uname -s)}"   # UNIKEY_OS lets you test the other branch with --dry-run
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# Newest release that has an asset matching the pattern (releases come newest first).
# Prints the asset URL. SHA256SUMS is fetched from the same release.
find_asset() {
  local pattern="$1" json
  json="$(curl -fsSL "$API?per_page=30")" || die "Không gọi được GitHub API (có thể hết giới hạn, thử lại sau)."
  printf '%s\n' "$json" | grep -o '"browser_download_url": *"[^"]*"' | sed 's/.*"\(https[^"]*\)"/\1/' \
    | grep -E "$pattern" | head -n1
}

download_verified() {
  local url="$1" name sums dir want got
  name="${url##*/}"
  dir="${url%/*}"
  say "Tải $name"
  curl -fL --progress-bar -o "$TMP/$name" "$url"
  curl -fsSL -o "$TMP/SHA256SUMS" "$dir/SHA256SUMS" \
    || die "Release không có SHA256SUMS, từ chối cài file chưa được kiểm tra."
  want="$(awk -v f="$name" '$2==f || $2=="*"f {print $1}' "$TMP/SHA256SUMS" | head -n1)"
  [ -n "$want" ] || die "SHA256SUMS không có dòng nào cho $name."
  got="$(sha256_of "$TMP/$name")"
  [ "$want" = "$got" ] || die "Sai mã SHA-256 của $name (cần $want, nhận $got)."
  say "SHA-256 khớp"
  echo "$TMP/$name"
}

install_macos() {
  local dest="$HOME/Library/Input Methods"
  if [ "$UNINSTALL" = 1 ]; then
    run pkill -x UnikeyRS 2>/dev/null || true
    run rm -rf "$dest/UnikeyRS.app"
    say "Đã gỡ. Đăng xuất rồi đăng nhập lại để bỏ VI-RS khỏi danh sách nguồn nhập."
    return
  fi
  need ditto; need xattr
  local url file
  url="$(find_asset 'VI-RS-IME-[0-9.]+\.zip$')"
  [ -n "$url" ] || die "Không tìm thấy bản VI-RS-IME cho macOS trong các release."
  file="$(download_verified "$url")"

  say "Giải nén"
  ditto -x -k "$file" "$TMP/unpacked"
  [ -d "$TMP/unpacked/UnikeyRS.app" ] || die "Gói tải về không chứa UnikeyRS.app."
  run xattr -dr com.apple.quarantine "$TMP/unpacked/UnikeyRS.app"

  say "Cài vào $dest"
  run mkdir -p "$dest"
  run pkill -x UnikeyRS 2>/dev/null || true
  run rm -rf "$dest/UnikeyRS.app"
  run ditto "$TMP/unpacked/UnikeyRS.app" "$dest/UnikeyRS.app"

  cat <<'EOF'

Xong. Làm tiếp:
  1. Đăng xuất rồi đăng nhập lại một lần.
  2. Cài đặt hệ thống > Bàn phím > Nguồn nhập > Chỉnh sửa > + > Tiếng Việt > VI-RS > Thêm.
  3. Chọn VI-RS ở menu nguồn nhập để gõ tiếng Việt (chọn ABC để gõ tiếng Anh).
Bộ gõ này không cần cấp quyền Trợ năng hay Override.
EOF
}

install_linux() {
  if [ "$UNINSTALL" = 1 ]; then
    command -v unikey-setup >/dev/null 2>&1 && run unikey-setup disable || true
    run sudo apt-get remove -y unikey-rs
    say "Đã gỡ gói unikey-rs."
    return
  fi
  [ -r /etc/os-release ] && . /etc/os-release || true
  case "${ID:-}${ID_LIKE:-}" in
    *ubuntu*|*debian*) ;;
    *) die "Chỉ hỗ trợ Ubuntu/Debian (có apt). Hệ thống này: ${PRETTY_NAME:-không rõ}." ;;
  esac
  local arch; arch="$(dpkg --print-architecture 2>/dev/null || uname -m)"
  [ "$arch" = amd64 ] || [ "$arch" = x86_64 ] || die "Bản dựng sẵn chỉ có cho amd64 (máy này: $arch). Hãy build từ mã nguồn (xem README)."
  need sudo

  local url file
  url="$(find_asset 'unikey-rs_[0-9.]+_amd64\.deb$')"
  [ -n "$url" ] || die "Không tìm thấy gói .deb trong các release."
  file="$(download_verified "$url")"

  say "Cài gói (cần mật khẩu sudo)"
  run sudo apt-get install -y "$file"

  cat <<'EOF'

Xong. Làm tiếp, bằng tài khoản người dùng thường (không dùng sudo):
  unikey-setup enable      # bật bộ gõ, rồi đăng xuất và đăng nhập lại
  unikey-daemon --check-layout   # chẩn đoán nếu không gõ được

Lưu ý: người dùng phải thuộc nhóm `input`, nên mọi chương trình chạy dưới tài khoản
đó đều đọc được phím gõ. Gói đã thêm quy tắc udev cần thiết.
EOF
}

# Tests source this file to reach the functions without installing anything.
[ "${UNIKEY_SOURCE_ONLY:-0}" = 1 ] && return 0

case "$OS" in
  Darwin) install_macos ;;
  Linux)  install_linux ;;
  *) die "Hệ điều hành '$OS' chưa được hỗ trợ (chỉ macOS và Ubuntu/Debian)." ;;
esac
