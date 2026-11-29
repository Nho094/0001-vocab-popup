# Vocab Popup

**vocab-popup** là một ứng dụng gọn nhẹ viết bằng Rust, giúp học và ôn tập từ vựng ngẫu nhiên thông qua hệ thống thông báo desktop (popup flashcard) trên Linux. Ứng dụng tự động phát thông báo theo chu kỳ thời gian định trước hoặc theo từng đợt (burst).

---

## Mục lục

1. [Tính năng nổi bật](#tính-năng-nổi-bật)
2. [Yêu cầu hệ thống](#yêu-cầu-hệ-thống)
3. [Cài đặt nhanh](#cài-đặt-nhanh)
4. [Cấu hình Systemd User Service](#cấu-hình-systemd-user-service)
5. [Hướng dẫn sử dụng CLI](#hướng-dẫn-sử-dụng-cli)
6. [Định dạng dữ liệu từ vựng](#định-dạng-dữ-liệu-từ-vựng)
7. [Tùy biến & Quản lý nâng cao](#tùy-biến--quản-lý-nâng-cao)
8. [Gỡ cài đặt](#gỡ-cài-đặt)

---

## Tính năng nổi bật

- **Nhẹ và nhanh:** Viết hoàn toàn bằng Rust tiêu chuẩn, không tốn tài nguyên hệ thống khi chạy ngầm.
- **Tương thích cao:** Hoạt động tốt trên mọi môi trường desktop Linux hỗ trợ chuẩn notification spec (GNOME, KDE Plasma, XFCE, Sway, Hyprland, v.v.) qua tiện ích `notify-send`.
- **Thuật toán trộn thông minh:** Sử dụng thuật toán xáo trộn Fisher-Yates cùng bộ sinh số giả ngẫu nhiên Xorshift64, cam kết không lặp lại từ ngay tại ranh giới giữa các chu kỳ.
- **Hỗ trợ chế độ phát liên tiếp (Burst):** Cho phép phát nhiều từ vựng liên tiếp trong mỗi đợt thông báo với khoảng cách tuỳ chỉnh.
- **Tích hợp Systemd:** Đi kèm cấu hình user service khởi động đồng bộ theo phiên giao diện đồ họa (`graphical-session.target`).

---

## Cài đặt Mako trên các bản phân phối Linux

- **Gentoo Linux:** Sử dụng Portage để cài đặt:
  ```bash
  sudo emerge --ask gui-apps/mako
  ```

- **Arch Linux:** Sử dụng Pacman:
  ```bash
  sudo pacman -S mako
  ```

- **Fedora Linux:** Sử dụng DNF:
  ```bash
  sudo dnf install mako
  ```

- **Ubuntu/Debian:** Sử dụng APT:
  ```bash
  sudo apt update
  sudo apt install mako
  ```

**Lưu ý:** Mako là notification daemon dành cho Wayland, có nhiệm vụ tiếp nhận và hiển thị thông báo trên màn hình. Để gửi thông báo bằng lệnh `notify-send`, cần cài thêm tiện ích `libnotify`:

- **Gentoo Linux:**
  ```bash
  sudo emerge --ask x11-libs/libnotify
  ```

- **Arch Linux:**
  ```bash
  sudo pacman -S libnotify
  ```

- **Fedora Linux:**
  ```bash
  sudo dnf install libnotify
  ```

- **Ubuntu/Debian:**
  ```bash
  sudo apt install libnotify-bin
  ```


---

## Cài đặt nhanh

Dự án cung cấp sẵn kịch bản `install.sh` giúp tự động hóa quá trình biên dịch tối ưu (release mode), sao chép binary vào `~/.local/bin`, tạo dữ liệu mẫu và nạp cấu hình `systemd user service`.

1. **Cấp quyền thực thi và chạy kịch bản cài đặt:**
   ```bash
   chmod +x install.sh
   ./install.sh
   ```

2. **Kiểm tra đường dẫn PATH:**
   Đảm bảo thư mục `~/.local/bin` đã có trong biến môi trường `PATH`. Nếu chưa, hãy thêm dòng sau vào file cấu hình shell (`~/.bashrc`, `~/.zshrc`, v.v.):
   ```bash
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. **Chạy thử nghiệm:**
   ```bash
   # Chạy thử 1 lần in ra màn hình terminal (không gửi thông báo GUI)
   vocab-popup --dry-run --once

   # Hoặc bắn thử 1 popup lên desktop
   vocab-popup --once --file ~/.local/share/vocab-popup/tu_vung.txt
   ```

---

## Cấu hình Systemd User Service

Ứng dụng được cấu hình để chạy dưới dạng **Systemd User Service**, tự động kích hoạt cùng với phiên đồ họa desktop của người dùng.

### Các lệnh quản lý dịch vụ

- **Bật và khởi chạy dịch vụ ngay:**
  ```bash
  systemctl --user enable --now vocab-popup.service
  ```

- **Kiểm tra trạng thái hoạt động:**
  ```bash
  systemctl --user status vocab-popup.service
  ```

- **Xem nhật ký hoạt động (logs):**
  ```bash
  journalctl --user -u vocab-popup.service -f
  ```

- **Tạm dừng dịch vụ:**
  ```bash
  systemctl --user stop vocab-popup.service
  ```

- **Khởi động lại dịch vụ:**
  ```bash
  systemctl --user restart vocab-popup.service
  ```

- **Hủy kích hoạt tự khởi động:**
  ```bash
  systemctl --user disable vocab-popup.service
  ```

---

## Hướng dẫn sử dụng CLI

Cú pháp tổng quát:
```bash
vocab-popup [TÙY CHỌN]
```

### Bảng tùy chọn dòng lệnh

| Tùy chọn | Giá trị mặc định | Giải thích chi tiết |
| :--- | :--- | :--- |
| `--file <PATH>` | `vocab/tu_vung.txt` | Đường dẫn tới file TSV chứa danh sách từ vựng. |
| `--interval <SECS>` | `300` (5 phút) | Khoảng cách thời gian nghỉ giữa các đợt nhắc từ (tính bằng giây). |
| `--burst <COUNT>` | `1` | Số lượng từ phát liên tiếp trong mỗi đợt nhắc. |
| `--burst-gap <SECS>` | `3` | Khoảng thời gian giãn cách giữa các từ trong cùng một đợt burst (giây). |
| `--once` | `false` | Chỉ phát đúng 1 lượt (hoặc 1 đợt burst) rồi tự động thoát chương trình. |
| `--dry-run` | `false` | Chế độ in kết quả ra terminal thay vì kích hoạt popup `notify-send`. |
| `-h`, `--help` | - | In ra màn hình menu hướng dẫn sử dụng và trợ giúp cú pháp. |

### Ví dụ sử dụng thực tế

- **Nhắc từ vựng mỗi 10 phút (600 giây):**
  ```bash
  vocab-popup --file ~/.local/share/vocab-popup/tu_vung.txt --interval 600
  ```

- **Mỗi lần nhắc phát 3 từ liên tiếp (burst), mỗi từ cách nhau 5 giây, chu kỳ lặp lại sau mỗi 15 phút:**
  ```bash
  vocab-popup --file ~/.local/share/vocab-popup/tu_vung.txt --burst 3 --burst-gap 5 --interval 900
  ```

- **Kiểm tra xem file từ vựng có đọc được không bằng dry-run:**
  ```bash
  vocab-popup --file ~/.local/share/vocab-popup/tu_vung.txt --dry-run --once
  ```

---

## Định dạng dữ liệu từ vựng

Dữ liệu từ vựng được lưu trữ dưới định dạng tệp văn bản phân cách bằng tab (**TSV** - Tab Separated Values), mã hóa UTF-8.

Cấu trúc gồm 3 cột theo thứ tự:
```tsv
word<TAB>meaning<TAB>ipa
```

### Ví dụ nội dung tệp:
```tsv
word	meaning	ipa
あおい	blue	aoi
えいが	movie	eːɡa
おおきい	big	oːkiː
かぎ	key	kaɡi
きおく	memory	kiokɯ
```

- Dòng đầu tiên là tiêu đề (header) `word\tmeaning\tipa`. Ứng dụng tự động nhận diện và bỏ qua dòng tiêu đề này.
- Các dòng trống hoặc dòng bắt đầu bằng dấu `#` (chú thích) sẽ được tự động bỏ qua.
- Nếu trường `meaning` hoặc `ipa` để trống, ứng dụng sẽ tự động căn chỉnh hiển thị tiêu đề và nội dung phù hợp mà không gây lỗi.

---

## Tùy biến & Quản lý nâng cao

### Điều chỉnh tham số của Systemd Service

Nếu muốn thay đổi tần suất nhắc từ vựng hoặc đổi tệp từ vựng chạy ngầm trong systemd, bạn có thể chỉnh sửa trực tiếp file dịch vụ của người dùng:

```bash
# Mở chỉnh sửa service override
systemctl --user edit vocab-popup.service
```
Hoặc chỉnh sửa trực tiếp file:
`~/.config/systemd/user/vocab-popup.service`

Ví dụ thay đổi chu kỳ sang 10 phút (600s) và phát mỗi đợt 2 từ:
```ini
[Service]
ExecStart=%h/.local/bin/vocab-popup --file %h/.local/share/vocab-popup/tu_vung.txt --interval 600 --burst 2 --burst-gap 4
```

Sau khi sửa xong, nạp lại cấu hình và khởi động lại dịch vụ:
```bash
systemctl --user daemon-reload
systemctl --user restart vocab-popup.service
```

---

## Gỡ cài đặt

Để gỡ bỏ hoàn toàn `vocab-popup` khỏi máy tính:

```bash
# 1. Dừng và hủy kích hoạt dịch vụ systemd
systemctl --user stop vocab-popup.service
systemctl --user disable vocab-popup.service

# 2. Xóa file cấu hình systemd và binary
rm -f ~/.config/systemd/user/vocab-popup.service
rm -f ~/.local/bin/vocab-popup
systemctl --user daemon-reload

# 3. (Tùy chọn) Xóa thư mục dữ liệu từ vựng nếu không còn dùng đến
rm -rf ~/.local/share/vocab-popup
```
