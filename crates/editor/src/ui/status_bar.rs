//! The schematic status bar, with a slot for workspace controls and the current zoom.

use crate::SchematicEditor;
use gpui_kit::{component::ActiveTheme, prelude::*, *};

pub(super) fn status_bar(editor: &SchematicEditor, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let zoom = format!(
        "{:.0}%",
        editor.view.zoom / xsim_project::SchematicView::default().zoom * 100.0
    );
    div()
        .debug_selector(|| "schematic-status".into())
        .flex()
        .items_center()
        .gap_4()
        .min_h(px(26.0))
        .px_3()
        .flex_shrink_0()
        .border_t_1()
        .border_color(theme.border)
        .text_xs()
        .text_color(theme.muted_foreground)
        .children(
            editor
                .status_bar_start
                .as_ref()
                .and_then(|render| render(cx)),
        )
        .child(
            div()
                .debug_selector(|| "schematic-zoom".into())
                .ml_auto()
                .flex_shrink_0()
                .font_family(theme.mono_font_family.clone())
                .child(zoom),
        )
}
