//! 【图片窗口】【标题栏绘制】细标题栏只容纳窗口按钮，标注工具栏由浮动面板绘制

use super::{Hit, controls, layout};
use crate::{editor::EditorState, renderer::Painter};
use tiny_skia::Rect;

/// 【图片窗口】【标题栏绘制】按state与monitor绘制细标题栏背景和窗口按钮，不修改原图或导出缓冲
pub(crate) fn draw(state: &mut EditorState, monitor: usize) {
    if !state.image_window.enabled || monitor != 0 {
        return;
    }
    let size = (
        state.placements[0].size.0 as u32,
        state.placements[0].size.1 as u32,
    );
    let height = layout::bar_height();
    let scale = state.placements[0].scale;
    let mut painter = Painter::new(&mut state.canvas[0])
        .with_scale(scale)
        .with_icons(&state.icons_cache);
    // 1. 【图片窗口】【标题栏背景】只铺满细标题栏，画布内容不再被整行工具挤压
    painter.fill_rounded(
        Rect::from_xywh(0.0, 0.0, size.0 as f32, height).unwrap(),
        0.0,
        crate::config::get().toolbar.background.get(),
    );
    // 2. 【图片窗口】【窗口操作】右侧三个按钮与标题栏同高居中，空白区域承担窗口拖动
    for (index, button) in [Hit::Close, Hit::Maximize, Hit::Minimize]
        .into_iter()
        .enumerate()
    {
        controls::draw(
            &mut painter,
            layout::button(size, height, index),
            button,
            state.image_window.hovered == Some(button),
            state.image_window.pressed == Some(button),
        );
    }
    if cfg!(target_os = "windows") {
        crate::ui::window_frame::draw_rectangular(&mut state.canvas[0], scale);
    } else {
        crate::ui::window_frame::draw(&mut state.canvas[0], scale);
    }
}
