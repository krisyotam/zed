use editor::{Editor, EditorElement, EditorStyle, MultiBufferOffset, ToOffset};
use gpui::{
    Action, App, ElementId, Entity, FocusHandle, Hsla, IntoElement, Pixels, Stateful, TextStyle,
    Window,
};
use settings::Settings;
use theme_settings::ThemeSettings;
use ui::{Chrome, Tooltip, prelude::*};

/// Height of the inputs in the find widget, borders included.
pub(crate) const FIND_INPUT_HEIGHT: Pixels = px(25.);
/// Height of the main query input of the project search, borders included.
pub(crate) const QUERY_INPUT_HEIGHT: Pixels = px(26.);
/// Square size of the option toggles that sit inside an input's right end.
pub(crate) const INPUT_TOGGLE_SIZE: Pixels = px(20.);
/// Square size of the icon buttons beside the inputs.
pub(crate) const WIDGET_BUTTON_SIZE: Pixels = px(22.);
/// Corner radius of the icon buttons beside the inputs.
pub(crate) const WIDGET_BUTTON_RADIUS: Pixels = px(5.);

const INPUT_RADIUS: Pixels = px(2.);
const INPUT_TOGGLE_RADIUS: Pixels = px(3.);
const INPUT_TEXT_INSET: Pixels = px(6.);
const INPUT_TOGGLE_GAP: Pixels = px(2.);

pub(super) enum HistoryNavigationDirection {
    Previous,
    Next,
}

pub(super) fn should_navigate_history(
    editor: &Entity<Editor>,
    direction: HistoryNavigationDirection,
    cx: &App,
) -> bool {
    let editor_ref = editor.read(cx);
    let snapshot = editor_ref.buffer().read(cx).snapshot(cx);
    if snapshot.max_point().row == 0 {
        return true;
    }
    let selections = editor_ref.selections.disjoint_anchors();
    if let [selection] = selections {
        let offset = selection.end.to_offset(&snapshot);
        match direction {
            HistoryNavigationDirection::Previous => offset == MultiBufferOffset(0),
            HistoryNavigationDirection::Next => offset == snapshot.len(),
        }
    } else {
        true
    }
}

pub(crate) enum ActionButtonState {
    Disabled,
    Toggled,
}

/// An exact pixel icon size, whatever rem size the window renders at.
pub(crate) fn icon_size(size: Pixels, window: &Window) -> IconSize {
    IconSize::Custom(rems(size / window.rem_size()))
}

/// A square icon button in the style of Cursor's find widget and search view:
/// a 16 px icon, a neutral fill on hover and a stronger fill while toggled on.
/// Disabled buttons dim their icon and take no hover fill.
pub(crate) fn widget_icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    size: Pixels,
    radius: Pixels,
    state: Option<ActionButtonState>,
    foreground: Hsla,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors();
    let disabled = matches!(state, Some(ActionButtonState::Disabled));
    let toggled = matches!(state, Some(ActionButtonState::Toggled));
    let icon_color = if disabled {
        colors.icon_disabled
    } else {
        foreground
    };
    let hover_background = Chrome::hover_background(cx);

    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(size)
        .h(size)
        .rounded(radius)
        .when(toggled, |this| this.bg(colors.text.opacity(0.12)))
        .when(!toggled && !disabled, |this| {
            this.cursor_pointer()
                .hover(move |style| style.bg(hover_background))
        })
        .child(
            Icon::new(icon)
                .size(icon_size(Chrome::ICON_SIZE, window))
                .color(Color::Custom(icon_color)),
        )
}

/// An option toggle that sits inside the right end of an input, such as match
/// case or whole word.
pub(crate) fn input_toggle_button(
    id: impl Into<ElementId>,
    icon: IconName,
    toggled: bool,
    foreground: Hsla,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    widget_icon_button(
        id,
        icon,
        INPUT_TOGGLE_SIZE,
        INPUT_TOGGLE_RADIUS,
        toggled.then_some(ActionButtonState::Toggled),
        foreground,
        window,
        cx,
    )
}

/// A 22 px icon button that dispatches `action`, focusing `focus_handle` first
/// so the action reaches the search bar.
pub(crate) fn render_action_button(
    id_prefix: &'static str,
    icon: ui::IconName,
    button_state: Option<ActionButtonState>,
    tooltip: &'static str,
    action: &'static dyn Action,
    focus_handle: FocusHandle,
    foreground: Hsla,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let disabled = matches!(button_state, Some(ActionButtonState::Disabled));
    widget_icon_button(
        SharedString::from(format!("{id_prefix}-{}", action.name())),
        icon,
        WIDGET_BUTTON_SIZE,
        WIDGET_BUTTON_RADIUS,
        button_state,
        foreground,
        window,
        cx,
    )
    .when(!disabled, |this| {
        let focus_handle = focus_handle.clone();
        this.on_click(move |_, window, cx| {
            if !focus_handle.is_focused(window) {
                window.focus(&focus_handle, cx);
            }
            window.dispatch_action(action.boxed_clone(), cx);
        })
    })
    .tooltip(move |_window, cx| Tooltip::for_action_in(tooltip, action, &focus_handle, cx))
}

/// Fill of an input: a faint wash of ink in dark themes, the editor background
/// in light ones, as Cursor draws them.
pub(crate) fn input_fill(cx: &App) -> Hsla {
    let colors = cx.theme().colors();
    if cx.theme().appearance().is_light() {
        colors.editor_background
    } else {
        colors.text.opacity(0.04)
    }
}

/// Border of an input: the error color when its content is invalid, the
/// focused border while it has focus, a hairline otherwise.
pub(crate) fn input_border_color(focused: bool, has_error: bool, cx: &App) -> Hsla {
    let colors = cx.theme().colors();
    if has_error {
        Color::Error.color(cx)
    } else if focused {
        colors.border_focused
    } else if cx.theme().appearance().is_light() {
        colors.text.opacity(0.2)
    } else {
        colors.text.opacity(0.07)
    }
}

/// The box of a single line input. Callers set its width and add the text
/// field, then any option toggles, as children.
pub(crate) fn input_box(height: Pixels, border_color: Hsla, cx: &App) -> Div {
    h_flex()
        .flex_none()
        .min_h(height)
        .pl(INPUT_TEXT_INSET)
        .pr(px(1.))
        .border_1()
        .border_color(border_color)
        .rounded(INPUT_RADIUS)
        .bg(input_fill(cx))
}

/// The row of option toggles at the right end of an input.
pub(crate) fn input_toggles() -> Div {
    h_flex()
        .flex_none()
        .ml(INPUT_TOGGLE_GAP)
        .gap(INPUT_TOGGLE_GAP)
}

/// The text field of an input. `background` is the opaque color behind it,
/// which the editor paints under its text.
pub(crate) fn render_text_input(
    editor: &Entity<Editor>,
    background: Hsla,
    app: &App,
) -> impl IntoElement {
    let (color, use_syntax) = if editor.read(app).read_only(app) {
        (app.theme().colors().text_disabled, false)
    } else {
        (app.theme().colors().text, true)
    };

    let settings = ThemeSettings::get_global(app);
    let text_style = TextStyle {
        color,
        font_family: settings.ui_font.family.clone(),
        font_features: settings.ui_font.features.clone(),
        font_fallbacks: settings.ui_font.fallbacks.clone(),
        font_size: Chrome::TEXT_SIZE.into(),
        font_weight: settings.ui_font.weight,
        line_height: relative(1.4),
        ..TextStyle::default()
    };

    let mut editor_style = EditorStyle {
        background,
        local_player: app.theme().players().local(),
        text: text_style,
        ..EditorStyle::default()
    };
    if use_syntax {
        editor_style.syntax = app.theme().syntax().clone();
    }

    div()
        .flex_1()
        .min_w_0()
        .child(EditorElement::new(editor, editor_style))
}
