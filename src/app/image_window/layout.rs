//! 【图片窗口】【布局边界】窗口容纳并排浮动的主工具栏与动作工具栏，原图适配标题栏下方的画布

use crate::{
    config::toolbar_layout::Profile,
    ui::{
        image_window::INSET,
        image_window::layout as bar,
        toolbar::{Orientation, Toolbar},
    },
};
use tiny_skia::Rect;

/// 【图片窗口】【栏尺寸】按 profile 返回该工具栏单行尺寸，用于窗口最小宽度，不依据图片宽高换行
fn profile_size(profile: Profile) -> (f32, f32) {
    let config = crate::config::preferences::current();
    let mut toolbar = Toolbar::default();
    toolbar.items = profile.items(&config.toolbar_layout).into_owned();
    toolbar.orientation = Orientation::Horizontal;
    toolbar.arrange((100_000.0, 100_000.0));
    toolbar.size
}

/// 【图片窗口】【最小尺寸】无参数，返回容纳较宽一栏工具栏并保留画布的窗口最小宽高
pub(crate) fn minimum() -> (u32, u32) {
    let main = profile_size(Profile::Main);
    let action = profile_size(Profile::Actions);
    let width = (main.0.max(action.0) + INSET * 2.0).max(bar::controls_width() + INSET * 2.0);
    (
        width.ceil() as u32,
        (bar::bar_height() + 180.0 + INSET).ceil() as u32,
    )
}

/// 【图片窗口】【内容范围】按 size 返回细标题栏下方的图片视口，极小窗口仍保留非空区域
pub(crate) fn viewport(size: (u32, u32)) -> Rect {
    let top = bar::bar_height();
    Rect::from_xywh(
        INSET,
        top,
        (size.0 as f32 - INSET * 2.0).max(1.0),
        (size.1 as f32 - top - INSET).max(1.0),
    )
    .unwrap()
}

/// 【图片窗口】【工具位置】无参数，返回浮动主工具栏在标题栏下方的默认位置
pub(crate) fn toolbar_position() -> (f32, f32) {
    (INSET, bar::bar_height() + INSET)
}

/// 【图片窗口】【动作位置】按 size、main 与 action 返回动作工具栏默认位置；放不下并排时叠放到主栏下方
pub(crate) fn action_position(
    size: (f32, f32),
    main: (f32, f32),
    action: (f32, f32),
) -> (f32, f32) {
    let top = bar::bar_height() + INSET;
    let right = size.0 - action.0 - INSET;
    if right >= INSET + main.0 + INSET {
        (right, top)
    } else {
        (INSET, top + main.1 + INSET)
    }
}
