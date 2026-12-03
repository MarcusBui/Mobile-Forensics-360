// Mobile Forensics 360 v0.1 — vỏ desktop Tauri.
// Giao diện là file www/index.html (HTML/CSS/JS thuần), Rust chỉ làm vỏ
// desktop + 2 lệnh kiểm tra môi trường/USB.
//
// GIỚI HẠN AN TOÀN — BẮT BUỘC:
// - Chỉ KIỂM TRA sự hiện diện của công cụ qua PATH (Có / Không tìm thấy).
// - KHÔNG trích xuất dữ liệu, KHÔNG tự kết nối thiết bị, KHÔNG vượt khóa,
//   KHÔNG đọc mật mã, KHÔNG phục hồi vùng nhớ đã xóa.
// - Mọi thao tác nhập/xuất dữ liệu đều do người dùng bấm tay trong giao diện
//   web và được ghi vào Nhật ký xử lý.
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
pub struct ToolStatus {
    pub tool: String,
    pub found: bool,
    pub detail: String,
}

#[derive(Serialize)]
pub struct UsbStatus {
    pub status: String,
    pub detail: String,
    pub guidance: String,
}

/// Tìm một chương trình trong PATH. Trên Windows thử thêm .exe/.bat/.cmd.
fn find_in_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        #[cfg(windows)]
        {
            for ext in ["exe", "bat", "cmd"] {
                let candidate = dir.join(format!("{name}.{ext}"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        #[cfg(not(windows))]
        {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Kiểm tra sự hiện diện của các công cụ phân tích qua PATH.
/// Chỉ báo Có / Không tìm thấy — không chạy trích xuất, không chạm thiết bị.
#[tauri::command]
fn check_environment() -> Vec<ToolStatus> {
    let tools: Vec<(&str, &str)> = vec![
        (
            "idevice_id",
            "libimobiledevice — nhận diện thiết bị iOS qua USB",
        ),
        (
            "ideviceinfo",
            "libimobiledevice — đọc thông tin thiết bị iOS",
        ),
        ("python", "Python — chạy iLEAPP / ALEAPP (nếu đã cài)"),
        ("ileapp", "iLEAPP — phân tích bản sao lưu iOS"),
        ("aleapp", "ALEAPP — phân tích bản sao lưu Android"),
        (
            "adb",
            "Android Debug Bridge — chỉ dùng khi thiết bị đã bật gỡ lỗi USB có quyền",
        ),
    ];
    let mut out: Vec<ToolStatus> = tools
        .into_iter()
        .map(|(name, note)| match find_in_path(name) {
            Some(p) => ToolStatus {
                tool: name.to_string(),
                found: true,
                detail: format!("Tìm thấy: {} — {}", p.display(), note),
            },
            None => ToolStatus {
                tool: name.to_string(),
                found: false,
                detail: format!("Không tìm thấy trong PATH — {note}"),
            },
        })
        .collect();

    // MTP / WPD trên Windows: chỉ kiểm tra DLL hệ thống, không kết nối thiết bị.
    #[cfg(windows)]
    {
        let sys32 = std::env::var("SystemRoot")
            .map(|r| PathBuf::from(r).join("System32").join("wpdmtp.dll"))
            .unwrap_or_default();
        let found = sys32.is_file();
        out.push(ToolStatus {
            tool: "MTP / WPD".to_string(),
            found,
            detail: if found {
                "wpdmtp.dll có trong System32 — Windows hỗ trợ MTP.".to_string()
            } else {
                "Không thấy wpdmtp.dll — kiểm tra lại Windows.".to_string()
            },
        });
    }
    #[cfg(not(windows))]
    {
        out.push(ToolStatus {
            tool: "MTP / WPD".to_string(),
            found: false,
            detail: "MTP / WPD chỉ kiểm tra được trên Windows — máy này không phải Windows."
                .to_string(),
        });
    }
    out
}

/// Trạng thái USB: v0.1 KHÔNG tự kết nối, KHÔNG quét thiết bị.
/// Chỉ trả về trạng thái "chưa xác minh" + hướng dẫn thao tác bằng tay.
#[tauri::command]
fn check_usb() -> UsbStatus {
    UsbStatus {
        status: "CHƯA XÁC MINH".to_string(),
        detail: "Chưa đủ thông tin — Quyền truy cập: CHƯA XÁC MINH. iOS: Không xác định · Apple USB: Không xác định · WPD: Không xác định. Chưa cài idevice_id trong PATH. Kiểm tra PnP chỉ hỗ trợ Windows. Số giao diện USB/WPD không phải số điện thoại; không xác nhận quyền truy cập dữ liệu.".to_string(),
        guidance: "Cắm cáp truyền dữ liệu, mở khóa thiết bị, bấm \"Tin cậy máy tính này\" khi được hỏi, rồi bấm \"Kiểm tra lại\". Chỉ kiểm tra thiết bị của mình hoặc thiết bị đã được cấp quyền.".to_string(),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![check_environment, check_usb])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
