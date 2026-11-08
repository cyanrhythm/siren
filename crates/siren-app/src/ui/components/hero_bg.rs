//! 详情页 hero 的封面取色背底（歌单 / 专辑）。
//!
//! ## 为什么分两层
//!
//! 视觉上是「封面主色压暗 → 面板色」的竖向渐变，但 **gpui 的渐变背景不参与圆角裁剪**
//!（只有纯色背景才裁）：整块铺渐变会把页面外壳的顶部圆角盖成直角
//!（实测：同一个 hero 只把渐变换成纯色，圆角立刻恢复）。
//!
//! 所以拆成两层：
//! - 整块铺**纯色**（渐变起始色）→ 圆角区只有纯色，圆角正常；
//! - 半径以下再铺渐变，起点颜色与纯色相同，看不出接缝。
//!
//! 放在 UI 层而不是 `theme`：`theme` 只定义颜色与尺寸，不该构造元素。

use gpui_kit::{div, linear_color_stop, linear_gradient, px, Background, Div, ParentElement as _, Rgba, Styled as _};

use crate::theme;

/// 给 hero 铺「封面主色 → 面板色」背景，同时保住顶部圆角。
///
/// 调用方需保证 hero 已有 `rounded_t(半径)` 与 `overflow_hidden`。
pub(crate) fn hero_cover(el: Div, color: Rgba, radius: f32) -> Div {
    let top = theme::darken(color, 0.42);
    el.relative().bg(top).child(
        div()
            .absolute()
            .top(px(radius))
            .left_0()
            .right_0()
            .bottom_0()
            .bg(gradient(color)),
    )
}

/// 「主色压暗 → 面板色」竖向渐变，仅供 [`hero_cover`] 铺在圆角半径以下。
fn gradient(color: Rgba) -> Background {
    linear_gradient(
        180.0,
        linear_color_stop(theme::darken(color, 0.42), 0.0),
        linear_color_stop(theme::pane(), 1.0),
    )
}
