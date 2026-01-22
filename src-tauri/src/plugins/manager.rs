// src-tauri/src/plugins/manager.rs
use std::path::PathBuf;
use tauri::{AppHandle, Manager, Runtime};
use crate::plugins::types::PluginManifest;
use crate::error::{PluginError, PluginResult};

pub struct PluginManager<R: Runtime> {
    app_handle: AppHandle<R>,
}

impl<R: Runtime> PluginManager<R> {
    pub fn new(app_handle: AppHandle<R>) -> Self {
        Self { app_handle }
    }

    pub fn get_plugin_dir(&self, id: &str) -> PluginResult<PathBuf> {
        Ok(self.app_handle.path().app_local_data_dir()?.join("plugins").join(id))
    }

    pub fn check_plugin(&self, id: &str, version: &str) -> PluginResult<bool> {
        let manifest_path = self.get_plugin_dir(id)?.join("manifest.json");
        
        if !manifest_path.exists() {
            return Ok(false);
        }

        let content = std::fs::read_to_string(&manifest_path)?;
        let manifest: PluginManifest = serde_json::from_str(&content)
            .map_err(|e| PluginError::InvalidManifest(e.to_string()))?;

        Ok(manifest.version == version)
    }
}