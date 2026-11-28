#!/usr/bin/env bash
# ==============================================================================
# Script cài đặt an toàn cho vocab-popup
# ==============================================================================
set -euo pipefail

# Màu hiển thị terminal
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

info() {
    printf "${BLUE}[INFO]${NC} %s\n" "$1"
}

success() {
    printf "${GREEN}[OK]${NC} %s\n" "$1"
}

warn() {
    printf "${YELLOW}[CẢNH BÁO]${NC} %s\n" "$1"
}

error() {
    printf "${RED}[LỖI]${NC} %s\n" "$1" >&2
}

abort() {
    error "$1"
    exit 1
}

# Lấy đường dẫn thư mục chứa script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

info "Bắt đầu cài đặt vocab-popup..."

# 1. Kiểm tra môi trường phụ thuộc
info "Kiểm tra các công cụ phụ thuộc..."

if ! command -v cargo &>/dev/null; then
    abort "Không tìm thấy 'cargo'. Vui lòng cài đặt Rust và Cargo (https://rustup.rs/) trước khi chạy kịch bản này."
fi

if ! command -v notify-send &>/dev/null; then
    warn "Không tìm thấy 'notify-send' (libnotify). Ứng dụng cần notify-send để hiển thị popup thông báo trên desktop."
    warn "Bạn có thể cài đặt bằng trình quản lý gói của hệ thống (ví dụ: sudo apt install libnotify-bin hoặc sudo pacman -S libnotify)."
fi

# 2. Thiết lập đường dẫn thư mục đích
BIN_DIR="${HOME}/.local/bin"
DATA_DIR="${HOME}/.local/share/vocab-popup"
SYSTEMD_USER_DIR="${HOME}/.config/systemd/user"

mkdir -p "$BIN_DIR"
mkdir -p "$DATA_DIR"
mkdir -p "$SYSTEMD_USER_DIR"

# 3. Biên dịch release
info "Đang biên dịch dự án ở chế độ Release (cargo build --release)..."
if ! cargo build --release; then
    abort "Quá trình biên dịch bằng Cargo thất bại."
fi

RELEASE_BIN="$SCRIPT_DIR/target/release/vocab-popup"
if [[ ! -f "$RELEASE_BIN" ]]; then
    abort "Không tìm thấy file thực thi sau khi biên dịch: $RELEASE_BIN"
fi

# 4. Triển khai file thực thi
info "Đang triển khai file thực thi vào $BIN_DIR/vocab-popup..."
install -m 755 "$RELEASE_BIN" "$BIN_DIR/vocab-popup"
success "Đã cài đặt binary: $BIN_DIR/vocab-popup"

# 5. Triển khai dữ liệu từ vựng mẫu
if [[ -f "$SCRIPT_DIR/vocab/tu_vung.txt" ]]; then
    if [[ ! -f "$DATA_DIR/tu_vung.txt" ]]; then
        info "Đang sao chép dữ liệu từ vựng mẫu vào $DATA_DIR/tu_vung.txt..."
        install -m 644 "$SCRIPT_DIR/vocab/tu_vung.txt" "$DATA_DIR/tu_vung.txt"
        success "Đã sao chép dữ liệu từ vựng vào: $DATA_DIR/tu_vung.txt"
    else
        info "File dữ liệu $DATA_DIR/tu_vung.txt đã tồn tại. Giữ nguyên dữ liệu hiện có (không ghi đè)."
    fi
fi

# 6. Triển khai cấu hình systemd service
SERVICE_SRC="$SCRIPT_DIR/systemd/vocab-popup.service"
if [[ -f "$SERVICE_SRC" ]]; then
    info "Đang triển khai systemd user service..."
    install -m 644 "$SERVICE_SRC" "$SYSTEMD_USER_DIR/vocab-popup.service"
    success "Đã triển khai $SYSTEMD_USER_DIR/vocab-popup.service"

    # Nạp lại daemon nếu systemctl khả dụng
    if command -v systemctl &>/dev/null; then
        info "Đang nạp lại cấu hình systemd user daemon..."
        systemctl --user daemon-reload || true
        info "Để kích hoạt tự động khởi động cùng phiên đồ họa, hãy chạy:"
        printf "    ${BLUE}systemctl --user enable --now vocab-popup.service${NC}\n"
    fi
fi

# Kiểm tra PATH
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
    warn "Thư mục $BIN_DIR hiện chưa có trong biến môi trường PATH của bạn."
    warn "Hãy thêm 'export PATH=\"\$HOME/.local/bin:\$PATH\"' vào ~/.bashrc hoặc ~/.zshrc."
fi

echo ""
success "Cài đặt vocab-popup hoàn tất thành công!"
info "Bạn có thể kiểm tra chạy thử ngay với lệnh:"
printf "    ${GREEN}vocab-popup --dry-run --once${NC}\n"
printf "Hoặc phát thử một thông báo popup:\n"
printf "    ${GREEN}vocab-popup --once --file %s/tu_vung.txt${NC}\n" "$DATA_DIR"
