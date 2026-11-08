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
//! ## 为什么还需要「角掩码」
//!
//! gpui 的裁剪遮罩是**矩形**的，外壳的圆角裁不掉子元素自己画的背景。歌单页的 hero 是
//! 跟着列表一起滚的：一旦 hero 顶边滚出视口，页面顶边露出的就是 hero 的内部直边，
//! 圆角就没了。`hero_top_corners` 用两层小方块把这两个角补回来（黑色打底 + 同色圆角块），
//! 补出来的颜色随滚动位置跟着 hero 渐变走，看不出补丁。
//!
//! 放在 UI 层而不是 `theme`：`theme` 只定义颜色与尺寸，不该构造元素。

use gpui_kit::{
    div, linear_color_stop, linear_gradient, px, AnyElement, Background, Div, IntoElement as _, ParentElement as _,
    Rgba, Styled as _,
};

use crate::theme;

/// 给 hero 铺「封面主色 → 面板色」背景，同时保住顶部圆角。
///
/// 调用方需保证 hero 已有 `rounded_t(半径)` 与 `overflow_hidden`。
pub(crate) fn hero_cover(el: Div, color: Rgba, radius: f32) -> Div {
    el.relative().bg(top_tint(color)).child(
        div()
            .absolute()
            .top(px(radius))
            .left_0()
            .right_0()
            .bottom_0()
            .bg(gradient(color)),
    )
}

/// 顶部两个角的补丁：贴在页面顶边，把「已经滚出视口的 hero 直边」补成圆角。
///
/// `color` 要用 [`hero_color_at`] 按当前滚动位置算，才能和身后的渐变无缝。
///
/// 做法：先铺一块 `2r × 2r` 的黑方块（盖掉直角），再盖一块同尺寸、只在角上带 `r` 圆角的
/// 同色块。`r` 不超过边长的一半，不会被 gpui「半径吃掉半边」夹断；弧线外露出的就是黑底，
/// 形状与页面外壳的圆角一致。
pub(crate) fn hero_top_corners(color: Rgba, radius: f32) -> AnyElement {
    let side = radius * 2.0;
    let corner = |left: bool| {
        let mut disc = div().size(px(side)).bg(color);
        disc = if left {
            disc.rounded_tl(px(radius))
        } else {
            disc.rounded_tr(px(radius))
        };
        div()
            .size(px(side))
            .flex_none()
            .bg(theme::window_bg())
            .child(disc)
            .into_any_element()
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(side))
        .flex()
        .justify_between()
        .child(corner(true))
        .child(corner(false))
        .into_any_element()
}

/// 滚动 `offset` 时，页面顶边处 hero 渐变的颜色（与 [`hero_cover`] 的渐变同一条函数）。
///
/// 渐变铺在 `radius..hero_h` 上、从「主色压暗」过渡到面板色，故按比例取即可。
pub(crate) fn hero_color_at(color: Rgba, offset: f32, hero_h: f32, radius: f32) -> Rgba {
    let span = (hero_h - radius).max(1.0);
    let t = ((offset - radius) / span).clamp(0.0, 1.0);
    mix(top_tint(color), theme::pane(), t)
}

/// 渐变起始色：封面主色压暗（与吸顶横栏同色）。
fn top_tint(color: Rgba) -> Rgba {
    theme::darken(color, 0.42)
}

/// 「主色压暗 → 面板色」竖向渐变，仅供 [`hero_cover`] 铺在圆角半径以下。
fn gradient(color: Rgba) -> Background {
    linear_gradient(
        180.0,
        linear_color_stop(top_tint(color), 0.0),
        linear_color_stop(theme::pane(), 1.0),
    )
}

/// 线性混色（`t = 0` 取 `from`，`t = 1` 取 `to`）。
fn mix(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    Rgba {
        r: lerp(from.r, to.r),
        g: lerp(from.g, to.g),
        b: lerp(from.b, to.b),
        a: 1.0,
    }
}
