use std::fmt::{self, Display, Formatter};

use gpui::{App, BoxShadow, Hsla, Pixels, Styled, hsla, px};
use theme::{ActiveTheme, Appearance};

use crate::Chrome;

/// Today, elevation is primarily used to add shadows to elements, and set the correct background for elements like buttons.
///
/// Elevation can be thought of as the physical closeness of an element to the
/// user. Elements with lower elevations are physically further away on the
/// z-axis and appear to be underneath elements with higher elevations.
///
/// In the future, a more complete approach to elevation may be added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevationIndex {
    /// On the layer of the app background. This is under panels, panes, and
    /// other surfaces.
    Background,
    /// The primary surface – Contains panels, panes, containers, etc.
    Surface,
    /// The same elevation as the primary surface, but used for the editable areas, like buffers
    EditorSurface,
    /// A surface that is elevated above the primary surface. but below washes, models, and dragged elements.
    ElevatedSurface,
    /// A surface above the [ElevationIndex::ElevatedSurface] that is used for dialogs, alerts, modals, etc.
    ModalSurface,
}

impl Display for ElevationIndex {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            ElevationIndex::Background => write!(f, "Background"),
            ElevationIndex::Surface => write!(f, "Surface"),
            ElevationIndex::EditorSurface => write!(f, "Editor Surface"),
            ElevationIndex::ElevatedSurface => write!(f, "Elevated Surface"),
            ElevationIndex::ModalSurface => write!(f, "Modal Surface"),
        }
    }
}

impl ElevationIndex {
    /// Returns an appropriate shadow for the given elevation index.
    pub fn shadow(self, cx: &App) -> Vec<BoxShadow> {
        let is_light = cx.theme().appearance() == Appearance::Light;

        match self {
            ElevationIndex::Surface => vec![],
            ElevationIndex::EditorSurface => vec![],

            // Cursor's menus and hover cards: one soft drop shadow.
            ElevationIndex::ElevatedSurface => vec![
                BoxShadow::new(
                    px(0.),
                    px(2.),
                    hsla(0., 0., 0., if is_light { 0.16 } else { 0.36 }),
                )
                .blur_radius(px(8.)),
            ],

            // Cursor's quick input: a tight shadow around the edge and two
            // wide ones below it.
            ElevationIndex::ModalSurface => {
                let shadow_color = hsla(0., 0., 0., if is_light { 0.085 } else { 0.24 });
                vec![
                    BoxShadow::new(px(0.), px(0.), shadow_color).blur_radius(px(4.)),
                    BoxShadow::new(px(0.), px(12.), shadow_color).blur_radius(px(24.)),
                    BoxShadow::new(px(0.), px(24.), shadow_color).blur_radius(px(36.)),
                ]
            }

            _ => vec![],
        }
    }

    /// Returns the background color for the given elevation index.
    pub fn bg(&self, cx: &mut App) -> Hsla {
        match self {
            ElevationIndex::Background => cx.theme().colors().background,
            ElevationIndex::Surface => cx.theme().colors().surface_background,
            ElevationIndex::EditorSurface => cx.theme().colors().editor_background,
            ElevationIndex::ElevatedSurface => cx.theme().colors().elevated_surface_background,
            ElevationIndex::ModalSurface => cx.theme().colors().elevated_surface_background,
        }
    }

    /// Returns a color that is appropriate a filled element on this elevation
    pub fn on_elevation_bg(&self, cx: &App) -> Hsla {
        match self {
            ElevationIndex::Background => cx.theme().colors().surface_background,
            ElevationIndex::Surface => cx.theme().colors().background,
            ElevationIndex::EditorSurface => cx.theme().colors().surface_background,
            ElevationIndex::ElevatedSurface => cx.theme().colors().background,
            ElevationIndex::ModalSurface => cx.theme().colors().background,
        }
    }

    /// Attempts to return a darker background color than the current elevation index's background.
    ///
    /// If the current background color is already dark, it will return a lighter color instead.
    pub fn darker_bg(&self, cx: &App) -> Hsla {
        match self {
            ElevationIndex::Background => cx.theme().colors().surface_background,
            ElevationIndex::Surface => cx.theme().colors().editor_background,
            ElevationIndex::EditorSurface => cx.theme().colors().surface_background,
            ElevationIndex::ElevatedSurface => cx.theme().colors().editor_background,
            ElevationIndex::ModalSurface => cx.theme().colors().editor_background,
        }
    }
}

/// Corner radius of Cursor's quick input (command palette and other pickers).
pub const PICKER_RADIUS: Pixels = px(8.);
/// Corner radius of Cursor's dropdown and context menus.
pub const MENU_RADIUS: Pixels = px(5.);
/// Corner radius of Cursor's tooltips.
pub const TOOLTIP_RADIUS: Pixels = px(4.);
/// Corner radius of Cursor's hover card and suggest widget.
pub const EDITOR_WIDGET_RADIUS: Pixels = px(3.);

/// The floating card of a picker: no border, a 1px ring of the text color
/// outside its edge and the modal shadow below it.
pub fn picker_surface<E: Styled>(element: E, cx: &App) -> E {
    let ring_opacity = match cx.theme().appearance() {
        Appearance::Dark => 0.08,
        Appearance::Light => 0.12,
    };
    let ring = BoxShadow::new(
        px(0.),
        px(0.),
        cx.theme().colors().text.opacity(ring_opacity),
    )
    .spread_radius(px(1.));
    let mut shadow = vec![ring];
    shadow.extend(ElevationIndex::ModalSurface.shadow(cx));
    element
        .bg(cx.theme().colors().elevated_surface_background)
        .rounded(PICKER_RADIUS)
        .shadow(shadow)
}

/// The floating card of a dropdown or context menu.
pub fn menu_surface<E: Styled>(element: E, cx: &App) -> E {
    element
        .bg(cx.theme().colors().elevated_surface_background)
        .rounded(MENU_RADIUS)
        .border_1()
        .border_color(Chrome::divider(cx))
        .shadow(ElevationIndex::ElevatedSurface.shadow(cx))
}

/// The floating card of a tooltip.
pub fn tooltip_surface<E: Styled>(element: E, cx: &App) -> E {
    element
        .bg(cx.theme().colors().elevated_surface_background)
        .rounded(TOOLTIP_RADIUS)
        .border_1()
        .border_color(Chrome::divider(cx))
        .shadow(ElevationIndex::ElevatedSurface.shadow(cx))
}

/// The floating card of the editor's hover, signature help and completion
/// documentation: a border of the text color at 15%, a 3px radius and the
/// menu shadow.
pub fn hover_card_surface<E: Styled>(element: E, cx: &App) -> E {
    element
        .bg(cx.theme().colors().elevated_surface_background)
        .rounded(EDITOR_WIDGET_RADIUS)
        .border_1()
        .border_color(hover_card_border(cx))
        .shadow(ElevationIndex::ElevatedSurface.shadow(cx))
}

/// Border of the hover card, also used for the lines between its sections.
pub fn hover_card_border(cx: &App) -> Hsla {
    cx.theme().colors().text.opacity(0.15)
}
