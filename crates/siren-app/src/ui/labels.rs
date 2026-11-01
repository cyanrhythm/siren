//! 共享 UI 文案。
//!
//! 同一句话在多处出现时**只写一次**：改措辞、统一省略号或标点、以后做多语言，
//! 都只需要动这里，不会再出现「这一页写『加载中…』、那一页写『加载中...』」的漂移。
//!
//! 只收**跨页面复用**的固定文案；带参数的句子（`format!("已缓存 {n} 首")`）留在调用处，
//! 免得常量变成半个模板引擎。
//!
//! 模块名用 `labels` 而不是 `text`：`theme::text`（字号层级）已经占了 `text` 这个名字。

/// 加载中的占位文案（各页统一用省略号 `…`，不用三个点）。
pub(crate) const LOADING: &str = "加载中…";
/// 失败重试按钮。
pub(crate) const RETRY: &str = "重试";
/// 对话框取消按钮。
pub(crate) const CANCEL: &str = "取消";
/// 关注 / 已关注。
pub(crate) const FOLLOW: &str = "关注";
pub(crate) const FOLLOWED: &str = "已关注";
/// 喜欢 / 取消喜欢。
pub(crate) const LIKE: &str = "喜欢";
pub(crate) const UNLIKE: &str = "取消喜欢";
/// 曲目右键菜单与歌单选择器共用的动作。
pub(crate) const ADD_TO_PLAYLIST: &str = "添加到歌单";
pub(crate) const PLAY_NEXT: &str = "下一首播放";
/// 队列面板标题与按钮提示。
pub(crate) const PLAY_QUEUE: &str = "播放队列";

#[cfg(test)]
mod tests {
    use super::*;

    /// 省略号用单字符 `…`，避免各页混用 `...`。
    #[test]
    fn loading_uses_single_char_ellipsis() {
        assert!(LOADING.ends_with('…'));
        assert!(!LOADING.contains("..."));
    }
}
