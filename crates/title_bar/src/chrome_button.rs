use gpui::{
    AnyView, ClickEvent, CursorStyle, Hsla, MouseButton, Role, Svg, Toggled, Transformation, svg,
};
use ui::{Chrome, prelude::*};

/// Cursor draws the menu bar and the window title in this face rather than
/// the UI font.
pub(crate) const TITLE_BAR_FONT_FAMILY: &str = "Liberation Sans";

const CORNER_RADIUS: Pixels = px(5.);
const LABEL_HORIZONTAL_PADDING: Pixels = px(8.);
const LABEL_LINE_HEIGHT: Pixels = px(22.);
const END_ICON_SIZE: Pixels = px(12.);
const END_ICON_GAP: Pixels = px(4.);
const DISABLED_OPACITY: f32 = 0.5;

enum ChromeButtonContent {
    Icon {
        name: IconName,
        transformation: Option<Transformation>,
    },
    Label(SharedString),
}

/// A flat title bar button measured in device pixels.
///
/// `Button` and `IconButton` size themselves in rems and use the ghost element
/// colors, so they cannot hit the exact sizes, radii and ink levels of the
/// reference title bar.
#[derive(IntoElement)]
pub(crate) struct ChromeButton {
    id: ElementId,
    content: ChromeButtonContent,
    end_icon: Option<IconName>,
    width: Option<Pixels>,
    height: Pixels,
    horizontal_padding: Pixels,
    corner_radius: Pixels,
    color: Option<Hsla>,
    flat: bool,
    toggled: Option<bool>,
    disabled: bool,
    aria_label: Option<SharedString>,
    tab_index: Option<isize>,
    tooltip: Option<Box<dyn Fn(&mut Window, &mut App) -> AnyView>>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    cursor_style: CursorStyle,
}

impl ChromeButton {
    fn new(id: impl Into<ElementId>, content: ChromeButtonContent) -> Self {
        Self {
            id: id.into(),
            content,
            end_icon: None,
            width: None,
            height: Chrome::ICON_BUTTON_SIZE,
            horizontal_padding: px(0.),
            corner_radius: CORNER_RADIUS,
            color: None,
            flat: false,
            toggled: None,
            disabled: false,
            aria_label: None,
            tab_index: None,
            tooltip: None,
            on_click: None,
            cursor_style: CursorStyle::PointingHand,
        }
    }

    /// A square icon button, 22 px with a 16 px icon.
    pub fn icon(id: impl Into<ElementId>, icon: IconName) -> Self {
        let mut button = Self::new(
            id,
            ChromeButtonContent::Icon {
                name: icon,
                transformation: None,
            },
        );
        button.width = Some(Chrome::ICON_BUTTON_SIZE);
        button
    }

    /// A text button in the title bar face, 22 px tall with 8 px side padding.
    pub fn label(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let mut button = Self::new(id, ChromeButtonContent::Label(label.into()));
        button.horizontal_padding = LABEL_HORIZONTAL_PADDING;
        button
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn horizontal_padding(mut self, padding: Pixels) -> Self {
        self.horizontal_padding = padding;
        self
    }

    pub fn corner_radius(mut self, radius: Pixels) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn icon_transformation(mut self, transformation: Transformation) -> Self {
        if let ChromeButtonContent::Icon {
            transformation: current,
            ..
        } = &mut self.content
        {
            *current = Some(transformation);
        }
        self
    }

    pub fn end_icon(mut self, icon: IconName) -> Self {
        self.end_icon = Some(icon);
        self
    }

    /// Never fills the background, neither on hover nor while toggled.
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = Some(tab_index);
        self
    }

    /// The tooltip is suppressed while the button is toggled, so a popover
    /// opened from it is not covered by its own tooltip.
    pub fn tooltip(mut self, tooltip: impl Fn(&mut Window, &mut App) -> AnyView + 'static) -> Self {
        self.tooltip = Some(Box::new(tooltip));
        self
    }
}

pub(crate) fn chrome_icon(icon: IconName, size: Pixels, color: Hsla) -> Svg {
    svg()
        .size(size)
        .flex_none()
        .path(icon.path())
        .text_color(color)
}

impl Clickable for ChromeButton {
    fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    fn cursor_style(mut self, cursor_style: CursorStyle) -> Self {
        self.cursor_style = cursor_style;
        self
    }
}

impl Toggleable for ChromeButton {
    fn toggle_state(mut self, selected: bool) -> Self {
        self.toggled = Some(selected);
        self
    }
}

impl Disableable for ChromeButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ChromeButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = self
            .color
            .unwrap_or_else(|| Chrome::title_bar_foreground(cx));
        let hover_background = Chrome::hover_background(cx);
        let is_toggled = self.toggled.unwrap_or(false);
        let is_clickable = self.on_click.is_some() && !self.disabled;

        let content = match self.content {
            ChromeButtonContent::Icon {
                name,
                transformation,
            } => chrome_icon(name, Chrome::ICON_SIZE, foreground)
                .when_some(transformation, |icon, transformation| {
                    icon.with_transformation(transformation)
                })
                .into_any_element(),
            ChromeButtonContent::Label(label) => div()
                .font_family(TITLE_BAR_FONT_FAMILY)
                .text_size(Chrome::TEXT_SIZE)
                .line_height(LABEL_LINE_HEIGHT)
                .whitespace_nowrap()
                .child(label)
                .into_any_element(),
        };

        h_flex()
            .id(self.id)
            .role(Role::Button)
            .when_some(self.aria_label, |this, label| this.aria_label(label))
            .when_some(self.toggled, |this, toggled| {
                this.aria_toggled(if toggled {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .when_some(self.tab_index, |this, tab_index| this.tab_index(tab_index))
            .flex_none()
            .justify_center()
            .h(self.height)
            .when_some(self.width, |this, width| this.w(width))
            .px(self.horizontal_padding)
            .gap(END_ICON_GAP)
            .rounded(self.corner_radius)
            .text_color(foreground)
            .when(self.disabled, |this| this.opacity(DISABLED_OPACITY))
            .when(!self.flat && is_toggled, |this| this.bg(hover_background))
            .when(is_clickable, |this| {
                this.cursor(self.cursor_style).when(!self.flat, |this| {
                    this.hover(|style| style.bg(hover_background))
                        .focus_visible(|style| style.bg(hover_background))
                })
            })
            .when_some(
                self.on_click.filter(|_| !self.disabled),
                |this, on_click| {
                    this.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            (on_click)(event, window, cx)
                        })
                },
            )
            .when_some(self.tooltip.filter(|_| !is_toggled), |this, tooltip| {
                this.tooltip(move |window, cx| tooltip(window, cx))
            })
            .child(content)
            .when_some(self.end_icon, |this, icon| {
                this.child(chrome_icon(icon, END_ICON_SIZE, foreground))
            })
    }
}
