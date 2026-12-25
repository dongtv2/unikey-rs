# Unikey-RS (`unikey-core` + `unikey-daemon`)

Bộ gõ tiếng Việt viết thuần bằng **Rust** (không `unsafe`), gồm:
- **`unikey-core`**: Port phần lõi xử lý Telex / SimpleTelex / SimpleTelex2 / VNI từ `ibus-unikey/ukengine` sang Rust, hỗ trợ đặt dấu thanh kiểu cũ/mới, bỏ dấu tự do, sửa dấu khi nhấn Backspace, hoàn tác phím đôi (`aaa → aa`, `ddd → dd`, `class → class`) và tự khôi phục từ tiếng Anh (`software `, `window `, `rust `...).
- **`unikey-daemon`**: Tầng `evdev` + `uinput` chạy nền dưới quyền user (`systemd --user`, không chạy `root`), hỗ trợ cả **GNOME Wayland** lẫn **Warp Terminal**, kèm phím tắt:
  - **`Super + Space`** hoặc **`Ctrl + Alt + Z`**: Bật / Tắt gõ tiếng Việt (có thông báo GNOME `notify-send`).
  - **`Ctrl + Alt + M`**: Chuyển nhanh chế độ xuất Unicode giữa **GNOME/GTK (`hex`)** ↔ **Warp/Terminal (`warp`)** ↔ **Clipboard (`clipboard`)**.

---

## Kiến trúc dự án

```text
~/personal/products/unikey-rs/
├── Cargo.toml
├── crates/
│   ├── unikey-core/       # Lõi xử lý tiếng Việt thuần Rust (0 dependency) + bộ unit test
│   └── unikey-daemon/     # Daemon Linux evdev + uinput + Unicode output cho Wayland & Warp
└── packaging/
    ├── 99-unikey-uinput.rules
    └── unikey-daemon.service
```

---

## Build, Test & Cài đặt

```bash
# Chạy toàn bộ unit test tiếng Việt (Telex, VNI, dấu cũ/mới, English auto-restore, keymap)
cargo test

# Build bản release & cài vào ~/.local/bin/
cargo build --release
install -m 0755 target/release/unikey-daemon ~/.local/bin/unikey-daemon

# Kiểm tra nhanh không cần /dev/uinput
unikey-daemon --self-test

# Liệt kê bàn phím vật lý mà daemon nhìn thấy
unikey-daemon --list-devices
```

---

## Chạy nền bằng `systemd --user`

> **Lưu ý quan trọng:**
> 1. Sau khi cài rule `/etc/udev/rules.d/99-unikey-uinput.rules` và thêm user vào nhóm `input`, cần **đăng xuất và đăng nhập lại Ubuntu 1 lần** để phiên làm việc nhận nhóm `input`.
> 2. **Tránh xung đột bộ gõ:** Khi bật `unikey-daemon`, hãy để nguồn nhập GNOME ở **`English (US)`** (không bật đồng thời `ibus-unikey` cùng lúc với `unikey-daemon`, nếu không sẽ bị gõ dấu 2 lần!).

```bash
# Bật chạy nền tự động mỗi lần đăng nhập
systemctl --user enable --now unikey-daemon.service

# Xem trạng thái & log thời gian thực
systemctl --user status unikey-daemon.service
journalctl --user -u unikey-daemon.service -f

# Tạm dừng khi muốn quay lại dùng ibus-unikey
systemctl --user stop unikey-daemon.service
```

---

## Tùy chỉnh cấu hình (`~/.config/unikey-rs/config.toml`)

Chỉnh tệp `~/.config/unikey-rs/config.toml` (đổi `input_method = "vni"`, `output_mode = "warp"`, `modern_tone = true`, ...) rồi khởi động lại service:
```bash
systemctl --user restart unikey-daemon.service
```

### Lưu ý khi dùng với Warp Terminal vs ứng dụng GNOME
- Trong **Chrome, Firefox, VS Code, GTK/GNOME apps**: chế độ **`hex`** (`Ctrl+Shift+U`) chạy trực tiếp không chạm vào clipboard.
- Trong **Warp Terminal** (hoặc terminal không nhận `Ctrl+Shift+U`): bấm **`Ctrl + Alt + M`** để chuyển sang chế độ **`warp`** (`wl-copy` + `Ctrl+Shift+V`, tự lưu & khôi phục clipboard text trước đó).

---

## Chế độ `xkb` (mặc định, dùng cho cả terminal lẫn ứng dụng đồ hoạ)

Daemon gõ mỗi chữ có dấu bằng một phím thật trên bảng phím `unikeyvn`.

```bash
mkdir -p ~/.config/xkb/{symbols,rules}
cp packaging/xkb/symbols/unikeyvn ~/.config/xkb/symbols/
cp packaging/xkb/rules/evdev.xml ~/.config/xkb/rules/
gsettings set org.gnome.desktop.input-sources sources "[('xkb', 'unikeyvn')]"
# Đăng xuất rồi đăng nhập lại để GNOME nhận bảng phím mới.
```

Chỉ giữ một nguồn nhập `unikeyvn`: nếu chuyển sang `us` hoặc `ibus Unikey` khi daemon đang chạy, chữ sẽ bị sai.

Quay lại `ibus-unikey`:

```bash
systemctl --user disable --now unikey-daemon.service
gsettings set org.gnome.desktop.input-sources sources "[('ibus', 'Unikey'), ('xkb', 'us')]"
```

- Biểu tượng **V / E** trên thanh trên cùng (cần extension AppIndicator): bấm vào rồi chọn **Tiếng Việt**, hoặc nhấp đúp, để chuyển Việt/Anh.

---

## Gói `.deb` (GNOME Wayland, Ubuntu 24.04+, bàn phím US)

```bash
packaging/build-deb.sh                     # tạo dist/unikey-rs_<version>_<arch>.deb
sudo apt install ./dist/unikey-rs_*.deb
unikey-setup enable                        # chạy bằng user thường, rồi đăng nhập lại
unikey-setup disable                       # tắt và trả lại nguồn nhập cũ
unikey-daemon --check-layout               # chẩn đoán khi không gõ được tiếng Việt
```

**Lưu ý bảo mật:** người dùng phải thuộc nhóm `input`, nên mọi chương trình chạy dưới tài khoản đó đều đọc được phím gõ.

Nếu đã cài thủ công trước đó, hãy xoá `~/.local/bin/unikey-daemon` và `~/.config/systemd/user/unikey-daemon.service` để dùng bản của gói.

---

## Đồng bộ font tiếng Việt toàn hệ thống (Ubuntu / GNOME / Web)

Font mặc định trên Ubuntu (`Ubuntu Sans`, `Ubuntu Sans Mono`, `DejaVu Sans Mono`) và một số font CSS web (`Helvetica`/`Nimbus Sans`, `Georgia`, `Trebuchet MS`) thiếu nhiều ký tự tiếng Việt có dấu, dễ gây lỗi trộn font lệch nét. Thư mục `packaging/fonts/` cung cấp sẵn **2 cách** đồng bộ sang bộ `Noto Sans` / `Noto Serif` / `Noto Sans Mono` (đủ 100% dấu tiếng Việt) cho toàn bộ hệ thống (GNOME, Terminal, GDM, Snap/Firefox, Flatpak và Web):

### Cách 1: Chạy trực tiếp 1 file script tự chứa (`setup-vi-fonts.sh`)

```bash
# Cài toàn hệ thống (tự cài fonts-noto-* nếu thiếu, ghi /etc/fonts/conf.d/ và cấu hình GNOME)
bash packaging/fonts/setup-vi-fonts.sh

# Hoặc tải chạy trực tiếp trên máy Ubuntu mới (không cần clone repo)
curl -fsSL https://raw.githubusercontent.com/dongtv2/unikey-rs/main/packaging/fonts/setup-vi-fonts.sh | bash

# Tùy chọn khác:
bash packaging/fonts/setup-vi-fonts.sh --user-only   # Chỉ cấu hình user hiện tại (không cần sudo)
bash packaging/fonts/setup-vi-fonts.sh --check       # Kiểm tra độ phủ 68 ký tự tiếng Việt
bash packaging/fonts/setup-vi-fonts.sh --uninstall   # Gỡ cấu hình và khôi phục font cũ
```

### Cách 2: Đóng gói và cài đặt bằng gói `.deb` (`unikey-vi-fonts`)

```bash
packaging/build-fonts-deb.sh                         # tạo dist/unikey-vi-fonts_<version>_all.deb
sudo apt install ./dist/unikey-vi-fonts_*.deb        # tự kéo fonts-noto-*, cấu hình Fontconfig & GNOME schema
unikey-fonts-setup --check                           # kiểm tra lại sau khi cài
sudo apt purge unikey-vi-fonts                       # gỡ sạch hoàn toàn
```

*(Khởi động lại Firefox hoặc các ứng dụng đang mở để nhận cấu hình font mới).*

---

## Giấy phép

Copyright (C) 2026 dongthan. Phát hành theo **GPL-3.0-or-later** (xem `LICENSE`), **không kèm bất kỳ bảo hành nào**.

Lõi `unikey-core` là bản chuyển sang Rust (có chỉnh sửa) của `ukengine` trong [ibus-unikey](https://github.com/vn-input/ibus-unikey), Copyright (C) 2000-2005 Phạm Kim Long, LGPL-2.0-or-later.

Đây là dự án độc lập, không liên kết với hoặc được bảo trợ bởi tác giả UniKey hay ibus-unikey.
