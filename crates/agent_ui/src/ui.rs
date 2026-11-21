mod agent_notification;
mod mention_crease;
mod model_selector_components;
mod sandbox_status_tooltip;
mod terminal_tool_header;
mod undo_reject_toast;

pub use agent_notification::*;
pub use mention_crease::*;
pub use model_selector_components::*;
pub use sandbox_status_tooltip::*;
pub use terminal_tool_header::*;
pub use undo_reject_toast::*;

/// An icon size of exactly `size`, whatever rem size the agent panel renders at.
pub fn icon_size_px(size: gpui::Pixels, window: &gpui::Window) -> ::ui::IconSize {
    ::ui::IconSize::Custom(gpui::rems(size / window.rem_size()))
}

/// Trigger of the composer's mode or profile selector: a fully rounded pill
/// with an icon, the current mode name and a chevron.
pub fn composer_pill_trigger(
    id: impl Into<gpui::ElementId>,
    icon: ::ui::IconName,
    label: Option<gpui::SharedString>,
    disabled: bool,
    window: &gpui::Window,
    cx: &gpui::App,
) -> ::ui::ButtonLike {
    use ::ui::prelude::*;

    let foreground = cx.theme().colors().text;
    let glyph_color = Color::Custom(foreground.opacity(0.5));

    ::ui::ButtonLike::new(id)
        .style(ButtonStyle::Transparent)
        .size(ButtonSize::None)
        .height(px(20.).into())
        .disabled(disabled)
        .child(
            h_flex()
                .h(px(20.))
                .flex_none()
                .pl(px(8.))
                .pr(px(4.))
                .py(px(2.))
                .gap(px(2.))
                .rounded_full()
                .bg(foreground.opacity(0.14))
                .opacity(0.8)
                .hover(|style| style.opacity(1.))
                .child(
                    Icon::new(icon)
                        .size(icon_size_px(px(16.), window))
                        .color(glyph_color),
                )
                .when_some(label, |this, label| {
                    this.child(
                        div()
                            .px(px(2.))
                            .text_size(px(13.))
                            .line_height(px(16.))
                            .text_color(foreground.opacity(0.74))
                            .whitespace_nowrap()
                            .child(label),
                    )
                })
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(icon_size_px(px(14.), window))
                        .color(glyph_color),
                ),
        )
}

/// Trigger of the composer's model or agent selector: plain 13 px text with a
/// chevron, no fill until hovered.
pub fn composer_text_trigger(
    id: impl Into<gpui::ElementId>,
    label: gpui::SharedString,
    leading_icon: Option<::ui::Icon>,
    disabled: bool,
    window: &gpui::Window,
    cx: &gpui::App,
) -> ::ui::ButtonLike {
    use ::ui::prelude::*;

    let foreground = cx.theme().colors().text;

    ::ui::ButtonLike::new(id)
        .style(ButtonStyle::Subtle)
        .size(ButtonSize::None)
        .height(px(20.).into())
        .disabled(disabled)
        .child(
            h_flex()
                .h(px(20.))
                .min_w_0()
                .px(px(5.))
                .gap(px(4.))
                .when_some(leading_icon, |this, icon| {
                    this.child(
                        icon.size(icon_size_px(px(14.), window))
                            .color(Color::Custom(foreground.opacity(0.74))),
                    )
                })
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .line_height(px(16.))
                        .text_color(foreground.opacity(if disabled { 0.36 } else { 0.86 }))
                        .child(label),
                )
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(icon_size_px(px(14.), window))
                        .color(Color::Custom(foreground.opacity(0.5))),
                ),
        )
}

/// Returns the appropriate [`DocumentationSide`] for documentation asides
/// in the agent panel, based on the current dock position.
pub fn documentation_aside_side(cx: &gpui::App) -> ui::DocumentationSide {
    use agent_settings::AgentSettings;
    use settings::Settings;
    use ui::DocumentationSide;

    match AgentSettings::get_global(cx).dock {
        settings::DockPosition::Left => DocumentationSide::Right,
        settings::DockPosition::Bottom | settings::DockPosition::Right => DocumentationSide::Left,
    }
}
