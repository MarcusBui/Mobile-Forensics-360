# Mobile Forensics 360 — v0.1

**Phân tích dữ liệu thiết bị di động đã được cấp quyền — bản Windows EXE (Tauri 2 + giao diện web).**

Giao diện bám theo ảnh mẫu "MOBILE FORENSICS 360 V6": sidebar xanh đậm, hồ sơ
`Dữ liệu minh họa - DEMO-001 [MẪU]`, banner vàng "DỮ LIỆU MINH HỌA – không phải
điện thoại thật".

## Nguyên tắc an toàn — bắt buộc

- Chỉ xử lý **thiết bị của mình hoặc thiết bị đã được cấp quyền**.
- **Không** vượt khóa, **không** đọc mật mã, **không** trích xuất tự động / ngầm,
  **không** phục hồi vùng nhớ đã xóa.
- **Không** giải mã bản sao lưu mã hóa khi không có mật khẩu.
- Lệnh Rust chỉ **kiểm tra sự hiện diện** của công cụ qua PATH (Có / Không tìm
  thấy) — không chạy trích xuất, không tự kết nối thiết bị.
- Mọi thao tác nhập / xuất đều ghi vào **Nhật ký xử lý** trong app.

## Cấu trúc

```
mobile-forensics-360/
├── README.md                  — file này
├── HUONG_DAN_BUILD.md         — cách build + chạy trên Windows
├── package.json               — script desktop:dev / desktop:build / desktop:icons
├── www/
│   └── index.html             — toàn bộ giao diện (1 file, vanilla JS, không CDN)
├── src-tauri/
│   ├── Cargo.toml             — package mobile-forensics-360, Tauri 2
│   ├── tauri.conf.json        — identifier vn.mf360.mobileforensics, cửa sổ 1280x800, bundle NSIS
│   ├── build.rs
│   ├── capabilities/default.json
│   ├── icons/icon.svg         — icon gốc (chạy desktop:icons để sinh PNG/.ico)
│   └── src/
│       ├── main.rs            — entry point
│       └── lib.rs             — lệnh check_environment + check_usb
└── .github/workflows/
    └── build-windows-exe.yml  — build NSIS trên Windows (để sẵn local, chưa đẩy)
```

## Tính năng v0.1

- **Tổng quan:** thẻ đếm theo từng loại bản ghi + hồ sơ DEMO-001.
- **Kết nối thiết bị:** 2 thẻ iPhone/iPad và Android, 3 bước kết nối iPhone
  (tự khai báo), khối Kiểm tra môi trường và USB (gọi lệnh Rust khi chạy bản
  EXE; mở bằng trình duyệt thì báo rõ "chưa chạy trong Tauri"), khối xử lý
  khi không kết nối được.
- **Nhập nguồn dữ liệu:** chọn file JSON/CSV hoặc kéo-thả, parse hoàn toàn
  trên máy, thêm vào "Tất cả bản ghi", ghi log.
- **Phân tích:** Lịch sử web, Ứng dụng, Hình ảnh – Video, Tin nhắn, Cuộc gọi —
  mỗi loại 10 bản ghi mẫu tiếng Việt, có tìm kiếm + lọc, bấm 1 dòng xem chi tiết.
- **Đối chiếu bản sao:** so sánh 2 mã băm (khớp / khác + vị trí khác đầu tiên),
  so sánh 2 tập bản ghi mẫu (phát hiện dòng chỉ có ở 1 tập).
- **Tất cả bản ghi:** gộp mọi loại + bản ghi đã nhập, tìm kiếm + lọc theo loại.
- **Trạng thái hệ thống:** môi trường chạy + bảng công cụ đã phát hiện.
- **Nhật ký xử lý:** log mọi thao tác, xuất TXT.
- **Báo cáo & nguồn:** xuất báo cáo TXT tóm tắt, xuất tất cả bản ghi ra CSV.

## Chạy thử nhanh bằng trình duyệt (không cần build)

```bash
cd mobile-forensics-360
npx --yes serve -l 1420 www
# mở http://localhost:1420
```

Hoặc mở trực tiếp file `www/index.html` bằng trình duyệt. Ở chế độ này khối
"Kiểm tra môi trường và USB" sẽ báo rõ là chưa chạy trong Tauri — đó là hành
vi đúng, không phải lỗi.

## Build bản Windows EXE

Xem `HUONG_DAN_BUILD.md`. Tóm tắt: cài Rust (rustup) + Node 20+ + VS Build
Tools C++, rồi:

```bash
npm install
npm run desktop:icons   # sinh icon PNG/.ico từ icon.svg (chỉ cần 1 lần)
npm run desktop:build   # ra file cài đặt NSIS trong src-tauri/target/release/bundle/nsis/
```

## Giới hạn v0.1 — nói rõ

- Chưa đọc USB thật, chưa parse bản sao lưu iTunes / Android thật.
- Chưa nhúng iLEAPP / ALEAPP; chưa giải mã bản sao lưu mã hóa.
- Chưa tạo thêm / xóa hồ sơ (chỉ có DEMO-001).
- Dữ liệu mẫu + dữ liệu nhập chỉ nằm trong phiên làm việc (chưa lưu
  xuống đĩa); đóng app là mất bản ghi đã nhập — sẽ bổ sung lưu local ở bản sau.
- Chưa kiểm chứng build trên Windows / máy thật (xem HUONG_DAN_BUILD.md).

## Giấy phép / trách nhiệm

Chỉ dùng cho mục đích hợp pháp, trên thiết bị của mình hoặc khi đã được cấp
quyền bằng văn bản. Tác giả không chịu trách nhiệm với việc sử dụng sai mục đích.
