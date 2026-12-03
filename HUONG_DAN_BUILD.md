# Hướng dẫn build & chạy — Mobile Forensics 360 v0.1

## 1. Chạy thử nhanh bằng trình duyệt (không cần build)

Dùng để xem giao diện và thử dữ liệu mẫu DEMO-001:

```bash
cd mobile-forensics-360
npx --yes serve -l 1420 www
```

Mở http://localhost:1420. Hoặc mở trực tiếp file `www/index.html`.

> Lưu ý: mở bằng trình duyệt thì khối "Kiểm tra môi trường và USB" sẽ báo
> "chưa chạy trong Tauri" — đó là hành vi đúng. Muốn kiểm tra thật thì chạy
> bản EXE theo mục 3.

## 2. Chuẩn bị máy Windows để build

Máy Windows 10/11 64-bit, cần:

1. **Rust** — cài qua rustup: https://rustup.rs — chạy `rustup-init.exe`,
   chọn cài đặt mặc định. Kiểm tra: `cargo --version` và `rustc --version`.
2. **Node.js 20+** — https://nodejs.org (bản LTS). Kiểm tra: `node --version`.
3. **VS Build Tools C++** — tải "Build Tools for Visual Studio" tại
   https://visualstudio.microsoft.com/downloads, khi cài đặt tick chọn
   **"Desktop development with C++"** (kèm Windows SDK). Đây là bước hay
   thiếu nhất — không có nó thì `npm run desktop:build` sẽ lỗi link.
4. **WebView2** — Windows 10/11 hiện đại đã có sẵn. Nếu máy cũ chưa có,
   cài từ https://developer.microsoft.com/microsoft-edge/webview2.

## 3. Build bản EXE

```bash
cd mobile-forensics-360
npm install
npm run desktop:icons   # sinh icon PNG/.ico/.icns từ src-tauri/icons/icon.svg (chỉ cần 1 lần)
npm run desktop:build   # build release, hơi lâu ở lần đầu (tải crate Rust)
```

File cài đặt nằm ở:

```
src-tauri/target/release/bundle/nsis/Mobile Forensics 360_0.1.0_x64-setup.exe
```

Chạy thử dev (không cần đóng gói):

```bash
npm run desktop:dev
```

## 4. Build bằng CI (khi đã có repo GitHub)

File `.github/workflows/build-windows-exe.yml` đã để sẵn: push lên nhánh
`main` (hoặc bấm Run workflow tay) là CI build NSIS trên `windows-latest`
và đăng artifact `mobile-forensics-360-windows` (giữ 30 ngày).

- Chỉ build **NSIS**, không build MSI (tên app có dấu tiếng Việt làm lỗi
  đóng gói WiX — giống bài học ở Quản lý Hồ sơ).
- Workflow dùng `npm install` (không dùng `npm ci`) vì v0.1 chưa commit
  `package-lock.json`; khi nào có lock file thì đổi lại `npm ci` cho chắc.

## 5. Lỗi thường gặp

| Lỗi | Cách xử lý |
| --- | --- |
| `link.exe not found` / lỗi link | Chưa cài VS Build Tools C++ (mục 2.3). Cài xong đóng mở lại terminal. |
| `tauri: command not found` | Chưa chạy `npm install`, hoặc chưa cài `@tauri-apps/cli`. |
| Icon lỗi / thiếu file icon | Chạy `npm run desktop:icons` trước khi build. |
| Build lần đầu rất lâu | Bình thường — Rust tải và biên dịch nhiều crate; các lần sau nhanh hơn. |
| Mở bằng trình duyệt báo "chưa chạy trong Tauri" | Không phải lỗi — mở bản EXE để dùng lệnh Rust thật. |

## 6. Trạng thái kiểm chứng (02/12/2026)

**Đã kiểm chứng local trên máy Linux này:**

- `node --check` trên JS trích ra từ `www/index.html` — đạt.
- `python -m json.tool` trên `tauri.conf.json`, `package.json`,
  `capabilities/default.json` — JSON hợp lệ.
- Harness Node tải `index.html`, kiểm tra: đủ 13 màn, đủ dữ liệu mẫu
  (10 bản ghi/loại), lọc/tìm kiếm, parse CSV, đối chiếu mã băm và 2 tập mẫu,
  xuất báo cáo — xem kết quả cụ thể trong báo cáo bàn giao.
- Chưa chạy `cargo check` / `cargo build`: máy này **không có Rust** và
  thiếu WebView2/webkit — build Tauri chỉ kiểm chứng được trên Windows
  (CI hoặc máy thật của user).

**Còn cần kiểm chứng:**

- CI Windows chạy `.github/workflows/build-windows-exe.yml` (build NSIS).
- Cài file `.exe` trên máy Windows của user, mở app, bấm "Kiểm tra lại"
  ở màn Kết nối thiết bị để xem lệnh Rust `check_environment` /
  `check_usb` trả về thật.
- Nhập 1 file JSON/CSV thật có quyền để thử đường nhập liệu.
