//! 应用目录能力。
//!
//! ## 实现方式
//!
//! **优先使用 `directories` crate**，而非自建实现。
//!
//! Siren 是全新项目，无 Melodia 的历史包袱——
//! Melodia 曾因 `directories-jvm` 会在 Windows 多插一层目录而否决它，
//! 但那是因为其已有用户数据在旧路径。详见 `docs/04-迁移规格.md § 2.1`。
//!
//! ## 目录约定
//!
//! | 用途 | 位置 |
//! |---|---|
//! | 数据（配置、登录态） | `data_dir` |
//! | 日志 | `data_dir/logs/` |
//! | 图片缓存 | `cache_dir/image_cache/`（已实现，`ui/cover_disk.rs`） |
//! | 音频缓存 | `cache_dir/audio_cache/`（已实现，`ui/audio_cache.rs`） |
//! | 元数据缓存 | `cache_dir/meta_cache/`（已实现，`meta_cache.rs`） |
//! | 歌词缓存 | `cache_dir/lyrics_cache/`（已实现，`lyrics_cache.rs`） |
//! | 下载临时 | `cache_dir/download_tmp/` |
//! | 默认下载目录 | `~/Music/Siren/` |
//!
//! ## 三平台输出示例
//!
//! ```text
//! 数据目录：
//!   Windows  %APPDATA%\Siren
//!   Linux    ~/.config/siren
//!   macOS    ~/Library/Application Support/com.cyanrhythm.Siren
//!
//! 缓存目录：
//!   Windows  %LOCALAPPDATA%\Siren\cache
//!   Linux    ~/.cache/siren
//!   macOS    ~/Library/Caches/com.cyanrhythm.Siren
//! ```

use std::path::PathBuf;

/// 缓存子目录名（`cache_dir/` 下的四个缓存各占一层）。
const IMAGE_CACHE_DIR: &str = "image_cache";
const AUDIO_CACHE_DIR: &str = "audio_cache";
const METADATA_CACHE_DIR: &str = "meta_cache";
const LYRICS_CACHE_DIR: &str = "lyrics_cache";

/// 数据目录（配置、登录态等需要持久化且用户可见的内容）。
///
/// 目录本身由 `siren_core::paths` 统一定义（那里是「com / cyanrhythm / Siren」的唯一真源），
/// 本模块只补缓存子目录，避免两处各写一份项目名。
pub fn data_dir() -> Option<PathBuf> {
    siren_core::paths::data_dir()
}

/// 缓存根目录（可随时删除、不参与备份）。
pub fn cache_dir() -> Option<PathBuf> {
    siren_core::paths::cache_dir()
}

/// 图片缓存目录（封面 / 头像的磁盘缓存，见 `docs/缓存优化.md` P2.3）。
pub fn image_cache_dir() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join(IMAGE_CACHE_DIR))
}

/// 音频缓存目录（播放过的歌曲字节，见 `ui/audio_cache.rs`）。
pub fn audio_cache_dir() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join(AUDIO_CACHE_DIR))
}

/// 元数据缓存目录（歌单/专辑/歌手详情的 JSON 快照，见 `meta_cache.rs`）。
pub fn metadata_cache_dir() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join(METADATA_CACHE_DIR))
}

/// 歌词缓存目录（解析后的歌词行，见 `lyrics_cache.rs`）。
pub fn lyrics_cache_dir() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join(LYRICS_CACHE_DIR))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 缓存目录必须位于 `cache_dir` 下、且与数据目录分开（缓存可清、数据不可）。
    #[test]
    fn image_cache_lives_under_cache_dir() {
        let (Some(cache), Some(images)) = (cache_dir(), image_cache_dir()) else {
            return; // 无 HOME 的环境（CI 容器）跳过
        };
        assert_eq!(images, cache.join(IMAGE_CACHE_DIR));
        assert!(images.starts_with(&cache));
        if let Some(data) = data_dir() {
            assert!(!images.starts_with(&data), "缓存不应写进数据目录");
        }
        // 音频 / 元数据缓存与之同级。
        if let Some(audio) = audio_cache_dir() {
            assert_eq!(audio, cache.join(AUDIO_CACHE_DIR));
            assert!(audio.starts_with(&cache));
        }
        if let Some(meta) = metadata_cache_dir() {
            assert_eq!(meta, cache.join(METADATA_CACHE_DIR));
            assert!(meta.starts_with(&cache));
        }
    }
}
