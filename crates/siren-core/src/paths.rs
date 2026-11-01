//! 应用数据位置：**唯一真源**（`directories` 的项目目录 + 各持久化文件名）。
//!
//! 之前 `ProjectDirs::from("com", "cyanrhythm", "Siren")` 在 core 的四个模块里各抄了一份、
//! 每份又各自拼 `xxx.json`：改目录或改文件名都得记住改五处。现在统一在这里定义，
//! `siren-platform::app_paths`（缓存目录）也委托本模块，平台层因此没有第二份 `"Siren"`。
//!
//! ## 目录约定
//!
//! | 用途 | 位置 |
//! |---|---|
//! | 数据（配置、登录态） | `data_dir` |
//! | 日志 | `data_dir/logs/` |
//! | 配置 / 会话文件 | `data_dir/config/`（`ProjectDirs::config_dir`） |
//! | 缓存（图片/音频/元数据/歌词） | `cache_dir`（见 `siren_platform::app_paths`） |
//!
//! 三平台示例见 `siren-platform/src/app_paths.rs` 的模块文档。

use std::path::PathBuf;

/// 反向域名限定符 / 组织 / 应用名（`directories` 的入参，三平台共用）。
pub(crate) const QUALIFIER: &str = "com";
pub(crate) const ORGANIZATION: &str = "cyanrhythm";
pub(crate) const APPLICATION: &str = "Siren";

/// 会话（登录态）。
pub const SESSION_FILE: &str = "session.json";
/// 用户设置。
pub const SETTINGS_FILE: &str = "settings.json";
/// 播放队列会话（结构变化时写）。
pub const PLAYBACK_QUEUE_FILE: &str = "playback_queue.json";
/// 播放进度状态（高频写）。
pub const PLAYBACK_STATE_FILE: &str = "playback_state.json";
/// 本地记录的「最近播放歌单」。
pub const RECENT_PLAYLISTS_FILE: &str = "local_recent_playlists.json";
/// 日志子目录名（数据目录下）。
pub const LOG_DIR_NAME: &str = "logs";

/// 项目目录（取不到 HOME / 无权限时为 `None`，调用方按「不持久化」降级）。
fn project_dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
}

/// 数据目录（持久化内容；用户可见）。
pub fn data_dir() -> Option<PathBuf> {
    project_dirs().map(|dirs| dirs.data_dir().to_path_buf())
}

/// 配置 / 会话文件所在目录。
pub fn config_dir() -> Option<PathBuf> {
    project_dirs().map(|dirs| dirs.config_dir().to_path_buf())
}

/// 缓存根目录（可随时删除，不参与备份）。
pub fn cache_dir() -> Option<PathBuf> {
    project_dirs().map(|dirs| dirs.cache_dir().to_path_buf())
}

/// 日志目录（`data_dir/logs`）。
pub fn log_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join(LOG_DIR_NAME))
}

/// 配置目录下的某个文件（名字用本模块的 `*_FILE` 常量）。
pub fn config_file(name: &str) -> Option<PathBuf> {
    config_dir().map(|dir| dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_file_lives_under_config_dir() {
        let (Some(dir), Some(file)) = (config_dir(), config_file(SETTINGS_FILE)) else {
            return; // 无 HOME 的环境跳过
        };
        assert_eq!(file, dir.join(SETTINGS_FILE));
        assert!(file.starts_with(&dir));
        // 配置与缓存必须分开：清缓存不能把登录态一起删了。
        if let Some(cache) = cache_dir() {
            assert!(!file.starts_with(&cache));
        }
    }

    #[test]
    fn log_dir_lives_under_data_dir() {
        let (Some(data), Some(logs)) = (data_dir(), log_dir()) else {
            return;
        };
        assert_eq!(logs, data.join(LOG_DIR_NAME));
        assert!(logs.starts_with(&data));
    }
}
