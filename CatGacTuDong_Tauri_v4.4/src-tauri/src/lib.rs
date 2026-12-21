#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Không thể khởi chạy ứng dụng Cắt Gác Tự Động");
}
