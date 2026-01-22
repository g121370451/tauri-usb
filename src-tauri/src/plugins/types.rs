use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,           // 唯一标识, 如 "stream-deck-mk2"
    pub version: String,      // 版本号
    pub name: String,         // 友好名称
    pub bin_name: String,     // bin 目录下可执行文件的名字
    pub main_ui: String,      // ui 目录下的入口文件，默认 index.html
}