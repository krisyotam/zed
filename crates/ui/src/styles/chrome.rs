use gpui::{App, Hsla, Pixels, px, rgb};
use theme::{ActiveTheme, Appearance};

/// Foreground levels and fixed sizes of the window chrome that have no theme
/// slot. Each color is the theme's text color at the opacity the Cursor themes
/// use for that role, which differs between light and dark.
pub struct Chrome;

impl Chrome {
    pub const TITLE_BAR_HEIGHT: Pixels = px(35.);
    pub const TAB_BAR_HEIGHT: Pixels = px(35.);
    pub const BREADCRUMBS_HEIGHT: Pixels = px(32.);
    pub const STATUS_BAR_HEIGHT: Pixels = px(22.);
    pub const ROW_HEIGHT: Pixels = px(22.);
    pub const SECTION_HEADER_HEIGHT: Pixels = px(22.);
    /// Square hit area of the small icon buttons in the title bar and tab bar.
    pub const ICON_BUTTON_SIZE: Pixels = px(22.);
    pub const ICON_SIZE: Pixels = px(16.);
    pub const TEXT_SIZE: Pixels = px(13.);
    pub const STATUS_TEXT_SIZE: Pixels = px(12.);
    pub const SECTION_HEADER_TEXT_SIZE: Pixels = px(11.);

    fn ink(cx: &App, dark: f32, light: f32) -> Hsla {
        let opacity = match cx.theme().appearance() {
            Appearance::Dark => dark,
            Appearance::Light => light,
        };
        cx.theme().colors().text.opacity(opacity)
    }

    /// Title bar text and icons, and the small icon buttons beside tabs.
    pub fn title_bar_foreground(cx: &App) -> Hsla {
        Self::ink(cx, 0.52, 0.66)
    }

    /// Text and icons in the sidebars and breadcrumbs.
    pub fn sidebar_foreground(cx: &App) -> Hsla {
        Self::ink(cx, 0.74, 0.74)
    }

    /// Status bar text and icons, placeholders.
    pub fn status_bar_foreground(cx: &App) -> Hsla {
        Self::ink(cx, 0.60, 0.60)
    }

    /// Labels of tabs that are not active.
    pub fn inactive_tab_foreground(cx: &App) -> Hsla {
        Self::ink(cx, 0.36, 0.74)
    }

    /// Uppercase section titles such as the project name above the file tree.
    pub fn section_header_foreground(cx: &App) -> Hsla {
        Self::ink(cx, 0.36, 0.74)
    }

    /// Hairlines between parts of the window.
    pub fn divider(cx: &App) -> Hsla {
        Self::ink(cx, 0.07, 0.08)
    }

    /// Fill of the one primary button on a surface (Commit), which the themes
    /// have no slot for. These are the button colors of the Cursor themes.
    pub fn primary_button_background(cx: &App) -> Hsla {
        match cx.theme().appearance() {
            Appearance::Dark => rgb(0x81A1C1).into(),
            Appearance::Light => rgb(0x2778C1).into(),
        }
    }

    /// Label and icon color on the primary button.
    pub fn primary_button_foreground(cx: &App) -> Hsla {
        match cx.theme().appearance() {
            Appearance::Dark => rgb(0x191C22).into(),
            Appearance::Light => rgb(0xFCFCFC).into(),
        }
    }

    /// Fill of a hovered row or button.
    pub fn hover_background(cx: &App) -> Hsla {
        Self::ink(cx, 0.07, 0.08)
    }

    /// Fill of the selected row in a focused list.
    pub fn selected_background(cx: &App) -> Hsla {
        Self::ink(cx, 0.12, 0.08)
    }
}
