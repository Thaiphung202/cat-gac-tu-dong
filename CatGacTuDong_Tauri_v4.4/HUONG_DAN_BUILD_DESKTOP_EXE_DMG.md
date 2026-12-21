# Hướng dẫn đóng gói bộ cài đặt Windows (.exe) & macOS (.dmg) — Tauri v2

Dự án này đóng gói nguyên vẹn **Cắt Gác Tự Động v4.1 Premium SaaS** (giữ nguyên 100% kết nối Supabase PostgreSQL, RLS, RBAC 6 cấp, 2FA TOTP, Email/SMS OTP, không cần Python hay Node.js trên máy người dùng cuối).

## Cách 1 (Nhanh nhất, không cần cài Rust trên máy): Build tự động bằng GitHub Actions
1. Tạo 1 repository GitHub (có thể để **Private**) và tải toàn bộ thư mục này lên.
2. Vào tab **Actions** → chọn workflow **Build Desktop Installers (Windows .exe + macOS .dmg)** → bấm **Run workflow**.
3. Chờ khoảng 6–10 phút, tải 2 file cài đặt thành phẩm trong mục **Artifacts**:
   - **Windows**: `CatGacTuDong-Windows-Setup-EXE` (chứa file `Cắt Gác Tự Động_4.1.0_x64-setup.exe` — nhấp đúp cài đặt, tự tạo icon Desktop & Start Menu, có trình gỡ cài đặt).
   - **macOS**: `CatGacTuDong-macOS-DMG` (chứa file `.dmg` chạy trên cả Intel & Apple Silicon).

## Cách 2: Build trực tiếp trên máy tính Windows / macOS của nhà phát triển
- Cài **Rust** (`rustup.rs`) và **Node.js LTS** (chỉ máy build cần cài, **máy người dùng cuối không cần cài gì**).
- Mở Terminal tại thư mục này và chạy:
  ```bash
  npm install
  npx tauri build
  ```
- File cài đặt sẽ xuất ra tại:
  - Windows: `src-tauri/target/release/bundle/nsis/`
  - macOS: `src-tauri/target/release/bundle/dmg/`

## Phát hành phiên bản cập nhật mới
1. Thay `dist/index.html` bằng bản HTML mới.
2. Tăng số `version` trong `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`.
3. Tạo tag Git mới (ví dụ `v4.2.0`) và push lên GitHub — Actions sẽ tự build bộ cài mới.

## Lưu ý bảo mật
- **Không** đưa `SUPABASE_SERVICE_ROLE_KEY` vào `dist/index.html`.
- Toàn bộ dữ liệu lịch gác & phân quyền lưu trên Supabase PostgreSQL (RLS), vì vậy cài lại hoặc nâng cấp app trên Windows/macOS **không làm mất dữ liệu**.
