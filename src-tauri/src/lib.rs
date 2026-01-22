// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod usb;
mod plugins;
mod error;
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // 创建并启动监听器
            let monitor = usb::create_monitor();
            monitor.start(app.handle().clone());

            let _plugin_manager = plugins::get_manager(app.handle().clone());
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
