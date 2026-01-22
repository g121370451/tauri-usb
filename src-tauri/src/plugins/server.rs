// src-tauri/src/plugins/server.rs
use tauri::{AppHandle, Manager, Runtime};
use tauri::http::{Response, Request, header};
use std::fs;
use crate::error::{PluginError, PluginResult};

/// 处理 plugin:// 协议请求
/// R: Tauri Runtime, 泛型约束
/// Request<Vec<u8>>: 明确 Body 类型为字节向量
pub fn handle_protocol<R: Runtime>(
    app: &AppHandle<R>, 
    request: Request<Vec<u8>>
) -> PluginResult<Response<Vec<u8>>> {
    let path_str = request.uri().path();
    let relative_path = path_str.strip_prefix("/").unwrap_or(path_str);
    
    // 路径拆分逻辑
    let mut parts = relative_path.splitn(2, '/');
    let plugin_id = parts.next().ok_or_else(|| PluginError::NotFound("Empty ID".into()))?;
    let asset_path = parts.next().unwrap_or("index.html");

    // 获取路径并检查安全性
    let base_dir = app.path().app_local_data_dir()?.join("plugins");
    let target_file = base_dir.join(plugin_id).join("ui").join(asset_path);

    // 基础防路径穿越检查
    if !target_file.starts_with(&base_dir) {
        return Err(PluginError::Http("Forbidden path access".into()));
    }

    let data = fs::read(&target_file).map_err(|_| PluginError::NotFound(asset_path.to_string()))?;
    
    let mime = match target_file.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };

    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(data)
        .map_err(|e| PluginError::Http(e.to_string()))
}