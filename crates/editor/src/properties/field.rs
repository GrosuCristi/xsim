//! The field widget of the properties form: optional label and an input
//! with a unit suffix. A rejected value turns the input's border red; no
//! text below the input repeats the value or explains the error (D28).

use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _,
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    div, prelude::FluentBuilder as _,
};

/// How one field is presented.
pub(super) struct Field {
    /// Label above the input; `None` inside tables with column headers.
    pub label: Option<&'static str>,
    /// Debug selector of the input; the input also gets `-error` while the
    /// field is invalid, the label `-label` and the unit `-unit`.
    pub selector: String,
    /// Unit symbol after the input (empty for none).
    pub unit: &'static str,
    /// Whether the text is rejected.
    pub invalid: bool,
    pub disabled: bool,
}

/// The rendered parts of a field, for a layout that lines up the inputs of
/// several fields (see [`super::sections::field_grid`]).
pub(super) struct FieldParts {
    pub label: Option<AnyElement>,
    pub input: AnyElement,
}

impl Field {
    pub(super) fn parts(self, input: &Entity<InputState>, cx: &App) -> FieldParts {
        let theme = cx.theme();
        let error_selector = format!("{}-error", self.selector);
        let label_selector = format!("{}-label", self.selector);
        let unit_selector = format!("{}-unit", self.selector);
        let input_selector = self.selector;
        let unit = self.unit;
        let input = Input::new(input)
            .small()
            .disabled(self.disabled)
            .when(!unit.is_empty(), |input| {
                input.suffix(
                    div()
                        .flex_none()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .debug_selector(move || unit_selector)
                        .child(unit),
                )
            })
            // The kit's focus style paints the border in its own colour, so
            // it would hide the error in the very field being typed in.
            .when(self.invalid, |input| {
                input.border_color(theme.danger).focus_bordered(false)
            });
        FieldParts {
            label: self.label.map(|label| {
                div()
                    .text_xs()
                    .font_medium()
                    .debug_selector(move || label_selector)
                    .child(label)
                    .into_any_element()
            }),
            input: div()
                .min_w_0()
                .debug_selector(move || input_selector)
                .child(
                    div()
                        .when(self.invalid, |input| {
                            input.debug_selector(move || error_selector)
                        })
                        .child(input),
                )
                .into_any_element(),
        }
    }

    /// The label and input stacked in one column.
    pub(super) fn render(self, input: &Entity<InputState>, cx: &App) -> AnyElement {
        let parts = self.parts(input, cx);
        v_flex()
            .min_w_0()
            .gap_1()
            .children(parts.label)
            .child(parts.input)
            .into_any_element()
    }
}
