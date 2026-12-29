# Unikey-RS (`unikey-core` + `unikey-daemon`)

Bộ gõ tiếng Việt viết thuần bằng **Rust** (không `unsafe`), gồm:
- **`unikey-core`**: Port phần lõi xử lý Telex / SimpleTelex / SimpleTelex2 / VNI từ `ibus-unikey/ukengine` sang Rust, hỗ trợ đặt dấu thanh kiểu cũ/mới, bỏ dấu tự do, sửa dấu khi nhấn Backspace, hoàn tác phím đôi (`aaa → aa`, `ddd → dd`, `class → class`) và tự khôi phục từ tiếng Anh (`software `, `window `, `rust `...).
- **`unikey-daemon`**: Tầng `evdev` + `uinput` chạy nền dưới quyền user (`systemd --user`, không chạy `root`), dành cho **GNOME Wayland**, gõ được cả trong terminal lẫn ứng dụng đồ hoạ. Phím tắt:
  - **`Super + Space`** hoặc **`Ctrl + Alt + Z`**: Bật / Tắt gõ tiếng Việt (có thông báo GNOME `notify-send`).

---

## Cài nhanh bằng một lệnh (macOS và Ubuntu/Debian)

```bash
curl -fsSL https://raw.githubusercontent.com/dongtv2/unikey-rs/main/install.sh | bash
```

Script tự nhận biết hệ điều hành, tải bản mới nhất từ GitHub Releases và **kiểm tra SHA-256** trước khi cài:
macOS cài bộ gõ VI-RS vào `~/Library/Input Methods`, Ubuntu/Debian (amd64) cài gói `.deb` bằng `apt`.
Thêm `--dry-run` để chỉ tải và kiểm tra, `--uninstall` để gỡ:

```bash
curl -fsSL https://raw.githubusercontent.com/dongtv2/unikey-rs/main/install.sh | bash -s -- --dry-run
```

## Kiến trúc dự án

```text
~/personal/products/unikey-rs/
├── Cargo.toml
├── crates/
│   ├── unikey-core/       # Lõi xử lý tiếng Việt thuần Rust (0 dependency) + bộ unit test
│   └── unikey-daemon/     # Daemon Linux evdev + uinput + bảng phím XKB cho GNOME Wayland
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

Chỉnh tệp `~/.config/unikey-rs/config.toml` (đổi `input_method = "vni"`, `modern_tone = true`, ...) rồi khởi động lại service:
```bash
systemctl --user restart unikey-daemon.service
```

---

## Bảng phím `unikeyvn`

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

- Biểu tượng **V / E** trên thanh trên cùng (cần extension AppIndicator): bấm vào rồi chọn **Tiếng Việt**, hoặc nhấp đúp, để chuyển Việt/Anh. Cùng menu đó có mục chọn kiểu gõ **Telex / VNI**, **Đặt dấu kiểu mới** (đổi ngay, được lưu cho lần sau) và **Giới thiệu**.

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

**Thanh tìm kiếm / địa chỉ:** để gợi ý tự động không làm sai chữ (`Coộng`), bộ gõ gõ thêm một dấu cách rồi xoá ngay trước khi sửa chữ. Nếu một ứng dụng nào đó bị ảnh hưởng, đặt `fix_autocomplete = false` trong file cấu hình.

**Mật khẩu:** bộ gõ không nhận biết được ô mật khẩu, hãy tắt tiếng Việt (Super+Space) trước khi gõ mật khẩu.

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

## Liên hệ và báo lỗi

- GitHub Issues: <https://github.com/dongtv2/unikey-rs/issues>
- Email: <thanvandong@gmail.com>

Khi báo lỗi, hãy cho biết phiên bản (`unikey-daemon --version`), bản Ubuntu, ứng dụng đang gõ, chuỗi phím đã bấm và chữ hiện ra. Đừng gửi nội dung riêng tư hay mật khẩu.

---

## Giấy phép

Copyright (C) 2026 dongthan. Phát hành theo **GPL-3.0-or-later** (xem `LICENSE`), **không kèm bất kỳ bảo hành nào**.

Lõi `unikey-core` là bản chuyển sang Rust (có chỉnh sửa) của `ukengine` trong [ibus-unikey](https://github.com/vn-input/ibus-unikey), Copyright (C) 2000-2005 Phạm Kim Long, LGPL-2.0-or-later.

Đây là dự án độc lập, không liên kết với hoặc được bảo trợ bởi tác giả UniKey hay ibus-unikey.

---

## macOS (nhánh `dev/macos`)

`unikey-macos` là app thanh menu: chặn phím bằng `CGEventTap`, đưa qua `unikey-core`, rồi gõ lại bằng sự kiện bàn phím tổng hợp. Dùng chung `~/.config/unikey-rs/config.toml` với bản Linux.

### Bộ gõ "VI-RS" (InputMethodKit, khuyên dùng, không cần cấp quyền)

Cài như một nguồn nhập của macOS, giống Telex của Apple: chữ đang gõ được gạch chân và chỉ gửi vào
ứng dụng khi kết thúc từ, nên không mất chữ và **không cần quyền Trợ năng / Override**.

```bash
packaging/macos-ime/build-ime.sh     # tạo dist/UnikeyRS.app (universal)
packaging/macos-ime/install.sh       # chép vào ~/Library/Input Methods
```

Sau đó đăng xuất/đăng nhập một lần, rồi vào Cài đặt → Bàn phím → Nguồn nhập → **+** → Tiếng Việt →
**VI-RS**. Chuyển sang ABC để gõ tiếng Anh. Telex/VNI và kiểu bỏ dấu đổi trong menu nguồn nhập
(hoặc `~/.config/unikey-rs/config.toml`). Bản tải về từ máy khác cần
`xattr -dr com.apple.quarantine UnikeyRS.app` vì chưa notarize.

Lõi Rust được nối với Swift qua crate `unikey-ffi` (giao diện C trong `crates/unikey-ffi/include/unikey.h`).
Một số terminal (JetBrains, mettanote) tự vẽ con trỏ nên con trỏ đứng đầu từ khi từ còn gạch chân.

### Tải bản dựng sẵn

Tải `Unikey-RS-<version>.dmg` (universal: Apple silicon + Intel) ở trang Releases, kéo `Unikey-RS.app` vào `/Applications`. App chưa được Apple notarize, nên nếu macOS chặn, chạy một lần:

```bash
xattr -dr com.apple.quarantine /Applications/Unikey-RS.app
```

### Đóng gói và cài

```bash
packaging/macos/build-app.sh     # tạo dist/Unikey-RS.app (universal) và dist/Unikey-RS-<version>.dmg
```

Kéo `Unikey-RS.app` vào `/Applications`, mở lần đầu bằng chuột phải → **Mở** (app ký ad-hoc, chưa notarize). Đặt `CODESIGN_IDENTITY="Developer ID Application: ..."` để ký bằng chứng chỉ thật.

### Cấp quyền

Cấp cho **Unikey-RS** tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng** và **Giám sát đầu vào**, rồi mở lại app. Kiểm tra bằng `Unikey-RS.app/Contents/MacOS/unikey-macos --check-permissions`.

Chữ ký ad-hoc đổi sau mỗi lần build nên macOS đòi cấp quyền lại, thậm chí gạt app khỏi danh sách. Để quyền được giữ nguyên, `build-app.sh` tự dùng chứng chỉ code-signing local tên **Unikey-RS Local** nếu có trong keychain (tạo một lần bằng Keychain Access → Certificate Assistant → Create a Certificate → Code Signing), hoặc chứng chỉ bạn chỉ định qua `CODESIGN_IDENTITY`.

### Chạy nền từ Terminal (khi macOS không giữ quyền cho app)

Chạy từ Terminal thì app mượn quyền của Terminal:

```bash
packaging/macos/unikey-bg.sh start     # stop | restart | status
```

Log nằm ở `~/Library/Logs/unikey-rs.log`. Thoát `Unikey-RS.app` trước, vì chỉ cho một bản chạy cùng lúc.

### Sử dụng

- Chữ **VN** / **EN** trên thanh menu cho biết trạng thái; bấm vào để đổi kiểu gõ (Telex/VNI), kiểu đặt dấu, bật **Khởi động cùng macOS** hoặc thoát.
- Bật/tắt tiếng Việt: **`Ctrl + Option + Z`**.
- Cần bàn phím layout **U.S.**; để nguồn nhập macOS là U.S., đừng bật bộ gõ Telex/VNI của hệ thống kẻo gõ dấu 2 lần.
- Tự khởi động: ghi `~/Library/LaunchAgents/com.dongthan.unikey-rs.plist` (hoặc `unikey-macos --install-agent` / `--uninstall-agent`).

### Chạy từ dòng lệnh

```bash
cargo build --release -p unikey-macos
target/release/unikey-macos --self-test   # không cần cấp quyền
target/release/unikey-macos               # cấp quyền cho Terminal thay vì app
```
