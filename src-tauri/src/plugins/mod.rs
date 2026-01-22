pub mod types;
pub mod server;
pub mod manager;

use tauri::{AppHandle, Runtime, http::Response};

pub fn init<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_uri_scheme_protocol("plugin", |ctx, request| {
        // 将自定义结果转换为 Response，如果出错则返回 404/500
        match server::handle_protocol(ctx.app_handle(), request) {
            Ok(res) => res,
            Err(e) => {
                eprintln!("Plugin Error: {}", e);
                Response::builder()
                    .status(404)
                    .body(format!("Plugin resource error: {}", e).into_bytes())
                    .unwrap_or_default() // 这里最后的保险，因为 builder 基本不会失败
            }
        }
    })
}

pub fn get_manager<R: Runtime>(app: AppHandle<R>) -> manager::PluginManager<R> {
    manager::PluginManager::new(app)
}