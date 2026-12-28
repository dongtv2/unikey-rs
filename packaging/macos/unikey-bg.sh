#!/usr/bin/env bash
# Run unikey-macos in the background from Terminal, so it borrows Terminal's privacy
# permissions (useful when macOS will not keep a grant for Unikey-RS.app itself).
#   unikey-bg.sh start | stop | restart | status
set -euo pipefail

BIN=${UNIKEY_BIN:-/Applications/Unikey-RS.app/Contents/MacOS/unikey-macos}
LOG=${UNIKEY_LOG:-$HOME/Library/Logs/unikey-rs.log}

running() { pgrep -x unikey-macos >/dev/null; }

case "${1:-status}" in
start)
    if running; then echo "Unikey-RS đang chạy (pid $(pgrep -x unikey-macos | head -1))."; exit 0; fi
    [ -x "$BIN" ] || { echo "Không thấy $BIN (đặt UNIKEY_BIN=...)"; exit 1; }
    mkdir -p "$(dirname "$LOG")"
    nohup "$BIN" >"$LOG" 2>&1 &
    disown
    sleep 1.5
    if running; then
        echo "Đã chạy nền (pid $!). Log: $LOG"
        grep -q "Không tạo được event tap" "$LOG" \
            && echo "Cảnh báo: chưa tạo được event tap — Terminal chưa có quyền. Xem $LOG"
    else
        echo "Không chạy được. Log:"; cat "$LOG"; exit 1
    fi
    ;;
stop)
    pkill -x unikey-macos && echo "Đã dừng." || echo "Không có tiến trình nào đang chạy."
    ;;
restart)
    "$0" stop || true
    sleep 1
    "$0" start
    ;;
status)
    if running; then echo "Đang chạy (pid $(pgrep -x unikey-macos | head -1))."; tail -3 "$LOG" 2>/dev/null || true
    else echo "Không chạy."; fi
    ;;
*) echo "Cách dùng: $0 start|stop|restart|status"; exit 2 ;;
esac
