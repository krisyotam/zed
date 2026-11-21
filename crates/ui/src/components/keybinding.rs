use std::rc::Rc;

use crate::PlatformStyle;
use crate::utils::capitalize;
use crate::{Icon, IconName, IconSize, h_flex, prelude::*};
use gpui::{
    Action, AnyElement, App, FocusHandle, Global, IntoElement, KeybindingKeystroke, Keystroke,
    Modifiers, Window, hsla, relative,
};
use itertools::Itertools;
use theme::Appearance;

#[derive(Debug)]
enum Source {
    Action {
        action: Box<dyn Action>,
        focus_handle: Option<FocusHandle>,
    },
    Keystrokes {
        /// A keybinding consists of a set of keystrokes,
        /// where each keystroke is a key and a set of modifier keys.
        /// More than one keystroke produces a chord.
        ///
        /// This should always contain at least one keystroke.
        keystrokes: Rc<[KeybindingKeystroke]>,
    },
}

impl Clone for Source {
    fn clone(&self) -> Self {
        match self {
            Source::Action {
                action,
                focus_handle,
            } => Source::Action {
                action: action.boxed_clone(),
                focus_handle: focus_handle.clone(),
            },
            Source::Keystrokes { keystrokes } => Source::Keystrokes {
                keystrokes: keystrokes.clone(),
            },
        }
    }
}

/// How a [`KeyBinding`] is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyBindingStyle {
    /// Muted text with the keys of a keystroke joined by `+` and the
    /// keystrokes of a chord separated by a space, as in Cursor's menus and
    /// tooltips.
    #[default]
    Text,
    /// Every key as a small cap with `+` between the keys of a keystroke, as in
    /// the rows of Cursor's command palette.
    Caps,
}

#[derive(Clone, Debug, IntoElement, RegisterComponent)]
pub struct KeyBinding {
    source: Source,
    style: KeyBindingStyle,
    size: Option<AbsoluteLength>,
    /// The [`PlatformStyle`] to use when displaying this keybinding.
    platform_style: PlatformStyle,
    /// Determines whether the keybinding is meant for vim mode.
    vim_mode: bool,
    /// Indicates whether the keybinding is currently disabled.
    disabled: bool,
}

struct VimStyle(bool);
impl Global for VimStyle {}

impl KeyBinding {
    /// Returns the highest precedence keybinding for an action. This is the last binding added to
    /// the keymap. User bindings are added after built-in bindings so that they take precedence.
    pub fn for_action(action: &dyn Action, cx: &App) -> Self {
        Self::new(action, None, cx)
    }

    /// Like `for_action`, but lets you specify the context from which keybindings are matched.
    pub fn for_action_in(action: &dyn Action, focus: &FocusHandle, cx: &App) -> Self {
        Self::new(action, Some(focus.clone()), cx)
    }
    pub fn has_binding(&self, window: &Window) -> bool {
        match &self.source {
            Source::Action {
                action,
                focus_handle: Some(focus),
            } => window
                .highest_precedence_binding_for_action_in(action.as_ref(), focus)
                .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))
                .is_some(),
            _ => false,
        }
    }

    pub fn set_vim_mode(cx: &mut App, enabled: bool) {
        cx.set_global(VimStyle(enabled));
    }

    fn is_vim_mode(cx: &App) -> bool {
        cx.try_global::<VimStyle>().is_some_and(|g| g.0)
    }

    pub fn new(action: &dyn Action, focus_handle: Option<FocusHandle>, cx: &App) -> Self {
        Self {
            source: Source::Action {
                action: action.boxed_clone(),
                focus_handle,
            },
            style: KeyBindingStyle::default(),
            size: None,
            vim_mode: KeyBinding::is_vim_mode(cx),
            platform_style: PlatformStyle::platform(),
            disabled: false,
        }
    }

    pub fn from_keystrokes(keystrokes: Rc<[KeybindingKeystroke]>, vim_mode: bool) -> Self {
        Self {
            source: Source::Keystrokes { keystrokes },
            style: KeyBindingStyle::default(),
            size: None,
            vim_mode,
            platform_style: PlatformStyle::platform(),
            disabled: false,
        }
    }

    /// Sets the [`PlatformStyle`] for this [`KeyBinding`].
    pub fn platform_style(mut self, platform_style: PlatformStyle) -> Self {
        self.platform_style = platform_style;
        self
    }

    /// Sets how this [`KeyBinding`] is drawn.
    pub fn style(mut self, style: KeyBindingStyle) -> Self {
        self.style = style;
        self
    }

    /// Draws every key of this [`KeyBinding`] as a small cap.
    pub fn caps(self) -> Self {
        self.style(KeyBindingStyle::Caps)
    }

    /// Sets the size for this [`KeyBinding`].
    pub fn size(mut self, size: impl Into<AbsoluteLength>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets whether this keybinding is currently disabled.
    /// Disabled keybinds will be rendered in a dimmed state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn vim_mode(mut self, vim_mode: bool) -> Self {
        self.vim_mode = vim_mode;
        self
    }

    /// Resolves this keybinding's keystrokes the same way rendering does
    /// (matching the visible accelerator). Returns `None` when there is no
    /// binding.
    fn resolve_keystrokes(&self, window: &Window, cx: &App) -> Option<Vec<KeybindingKeystroke>> {
        let keystrokes = match &self.source {
            Source::Action {
                action,
                focus_handle,
            } => {
                let binding = focus_handle
                    .clone()
                    .or_else(|| window.focused(cx))
                    .and_then(|focus| {
                        window.highest_precedence_binding_for_action_in(action.as_ref(), &focus)
                    })
                    .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))?;
                binding.keystrokes().to_vec()
            }
            Source::Keystrokes { keystrokes } => keystrokes.to_vec(),
        };
        (!keystrokes.is_empty()).then_some(keystrokes)
    }

    /// Resolves this keybinding to a human-readable shortcut string in the same
    /// platform format shown to sighted users (e.g. `"Ctrl-S"`, `"Command-S"`,
    /// or `"Ctrl-K Ctrl-S"` for a chord), matching the visible accelerator. This
    /// is the format AccessKit's `keyboard_shortcut` property expects. Returns
    /// `None` when there is no binding.
    pub fn keyboard_shortcut_text(&self, window: &Window, cx: &App) -> Option<SharedString> {
        let keystrokes = self.resolve_keystrokes(window, cx)?;
        let text = keystrokes
            .iter()
            .map(|keystroke| {
                keystroke_text(
                    keystroke.modifiers(),
                    keystroke.key(),
                    self.platform_style,
                    self.vim_mode,
                )
            })
            .join(" ");
        Some(text.into())
    }
}

fn render_key(
    key: &str,
    color: Option<Color>,
    platform_style: PlatformStyle,
    size: impl Into<Option<AbsoluteLength>>,
) -> AnyElement {
    let key_icon = icon_for_key(key, platform_style);
    match key_icon {
        Some(icon) => KeyIcon::new(icon, color).size(size).into_any_element(),
        None => {
            let key = capitalize(key);
            Key::new(&key, color).size(size).into_any_element()
        }
    }
}

/// Width of the gap between the keystrokes of a chord drawn as caps.
const KEY_CAP_CHORD_GAP: Pixels = px(10.);
/// Width of the gap between a cap and the `+` next to it.
const KEY_CAP_GAP: Pixels = px(2.);

fn render_key_cap(label: String, disabled: bool, cx: &App) -> AnyElement {
    let colors = cx.theme().colors();
    let bottom_edge = match cx.theme().appearance() {
        Appearance::Dark => hsla(0., 0., 0., 0.4),
        Appearance::Light => colors.text.opacity(0.14),
    };
    let text_color = if disabled {
        colors.text_disabled
    } else {
        colors.text.opacity(0.85)
    };

    h_flex()
        .flex_none()
        .h(px(18.))
        .px(px(3.))
        .rounded(px(3.))
        .bg(colors.text.opacity(0.10))
        .border_b_1()
        .border_color(bottom_edge)
        .text_size(px(11.))
        .line_height(px(11.))
        .text_color(text_color)
        .child(label)
        .into_any_element()
}

fn render_key_caps(
    keystrokes: &[KeybindingKeystroke],
    platform_style: PlatformStyle,
    vim_mode: bool,
    disabled: bool,
    cx: &App,
) -> AnyElement {
    let text_color = if disabled {
        cx.theme().colors().text_disabled
    } else {
        cx.theme().colors().text
    };

    h_flex()
        .debug_selector(|| {
            format!(
                "KEY_BINDING-{}",
                keystrokes
                    .iter()
                    .map(|k| k.key().to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        })
        .flex_none()
        .gap(KEY_CAP_CHORD_GAP)
        .children(keystrokes.iter().map(|keystroke| {
            let parts = keystroke_parts(
                keystroke.modifiers(),
                keystroke.key(),
                platform_style,
                vim_mode,
            );
            let mut elements = Vec::with_capacity(parts.len() * 2);
            for (index, part) in parts.into_iter().enumerate() {
                if index > 0 {
                    elements.push(
                        div()
                            .flex_none()
                            .text_size(px(13.))
                            .line_height(px(10.))
                            .text_color(text_color)
                            .child("+")
                            .into_any_element(),
                    );
                }
                elements.push(render_key_cap(part, disabled, cx));
            }
            h_flex()
                .flex_none()
                .gap(KEY_CAP_GAP)
                .children(elements)
        }))
        .into_any_element()
}

impl RenderOnce for KeyBinding {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let render_keybinding = |keystrokes: &[KeybindingKeystroke]| {
            let color = self.disabled.then_some(Color::Disabled);
            let platform_style = PlatformStyle::platform();
            let uses_text = self.vim_mode
                || matches!(
                    platform_style,
                    PlatformStyle::Linux | PlatformStyle::Windows
                );

            if self.style == KeyBindingStyle::Caps {
                return render_key_caps(
                    keystrokes,
                    platform_style,
                    self.vim_mode,
                    self.disabled,
                    cx,
                );
            }

            if uses_text {
                // Vim users read bindings in Vim's own `ctrl-w` notation.
                let delimiter = if self.vim_mode { "-" } else { "+" };
                let text = keystrokes
                    .iter()
                    .map(|keystroke| {
                        keystroke_parts(
                            keystroke.modifiers(),
                            keystroke.key(),
                            platform_style,
                            self.vim_mode,
                        )
                        .join(delimiter)
                    })
                    .join(" ");
                return h_flex()
                    .debug_selector(|| {
                        format!(
                            "KEY_BINDING-{}",
                            keystrokes
                                .iter()
                                .map(|k| k.key().to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    })
                    .flex_none()
                    .child(Key::new(text, color).size(self.size))
                    .into_any_element();
            }

            h_flex()
                .debug_selector(|| {
                    format!(
                        "KEY_BINDING-{}",
                        keystrokes
                            .iter()
                            .map(|k| k.key().to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                })
                .gap(DynamicSpacing::Base04.rems(cx))
                .flex_none()
                .children(keystrokes.iter().map(|keystroke| {
                    h_flex()
                        .flex_none()
                        .py_0p5()
                        .rounded_xs()
                        .text_color(cx.theme().colors().text_muted)
                        .children(render_keybinding_keystroke(
                            keystroke,
                            color,
                            self.size,
                            PlatformStyle::platform(),
                            self.vim_mode,
                        ))
                }))
                .into_any_element()
        };

        match self.source {
            Source::Action {
                action,
                focus_handle,
            } => focus_handle
                .or_else(|| window.focused(cx))
                .and_then(|focus| {
                    window.highest_precedence_binding_for_action_in(action.as_ref(), &focus)
                })
                .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))
                .map(|binding| render_keybinding(binding.keystrokes())),
            Source::Keystrokes { keystrokes } => Some(render_keybinding(keystrokes.as_ref())),
        }
        .unwrap_or_else(|| gpui::Empty.into_any_element())
    }
}

pub fn render_keybinding_keystroke(
    keystroke: &KeybindingKeystroke,
    color: Option<Color>,
    size: impl Into<Option<AbsoluteLength>>,
    platform_style: PlatformStyle,
    vim_mode: bool,
) -> Vec<AnyElement> {
    let use_text = vim_mode
        || matches!(
            platform_style,
            PlatformStyle::Linux | PlatformStyle::Windows
        );
    let size = size.into();

    if use_text {
        let element = Key::new(
            keystroke_text(
                keystroke.modifiers(),
                keystroke.key(),
                platform_style,
                vim_mode,
            ),
            color,
        )
        .size(size)
        .into_any_element();
        vec![element]
    } else {
        let mut elements = Vec::new();
        elements.extend(render_modifiers(
            keystroke.modifiers(),
            platform_style,
            color,
            size,
            true,
        ));
        elements.push(render_key(keystroke.key(), color, platform_style, size));
        elements
    }
}

fn icon_for_key(key: &str, platform_style: PlatformStyle) -> Option<IconName> {
    match key {
        "left" => Some(IconName::ArrowLeft),
        "right" => Some(IconName::ArrowRight),
        "up" => Some(IconName::ArrowUp),
        "down" => Some(IconName::ArrowDown),
        "backspace" => Some(IconName::Backspace),
        "delete" => Some(IconName::Backspace),
        "return" => Some(IconName::Return),
        "enter" => Some(IconName::Return),
        "tab" => Some(IconName::Tab),
        "space" => Some(IconName::Space),
        "escape" => Some(IconName::Escape),
        "pagedown" => Some(IconName::PageDown),
        "pageup" => Some(IconName::PageUp),
        "shift" if platform_style == PlatformStyle::Mac => Some(IconName::Shift),
        "control" if platform_style == PlatformStyle::Mac => Some(IconName::Control),
        "platform" if platform_style == PlatformStyle::Mac => Some(IconName::Command),
        "function" if platform_style == PlatformStyle::Mac => Some(IconName::Control),
        "alt" if platform_style == PlatformStyle::Mac => Some(IconName::Option),
        _ => None,
    }
}

pub fn render_modifiers(
    modifiers: &Modifiers,
    platform_style: PlatformStyle,
    color: Option<Color>,
    size: Option<AbsoluteLength>,
    trailing_separator: bool,
) -> impl Iterator<Item = AnyElement> {
    #[derive(Clone)]
    enum KeyOrIcon {
        Key(&'static str),
        Plus,
        Icon(IconName),
    }

    struct Modifier {
        enabled: bool,
        mac: KeyOrIcon,
        linux: KeyOrIcon,
        windows: KeyOrIcon,
    }

    let table = {
        use KeyOrIcon::*;

        [
            Modifier {
                enabled: modifiers.function,
                mac: Icon(IconName::Control),
                linux: Key("Fn"),
                windows: Key("Fn"),
            },
            Modifier {
                enabled: modifiers.control,
                mac: Icon(IconName::Control),
                linux: Key("Ctrl"),
                windows: Key("Ctrl"),
            },
            Modifier {
                enabled: modifiers.alt,
                mac: Icon(IconName::Option),
                linux: Key("Alt"),
                windows: Key("Alt"),
            },
            Modifier {
                enabled: modifiers.platform,
                mac: Icon(IconName::Command),
                linux: Key("Super"),
                windows: Key("Win"),
            },
            Modifier {
                enabled: modifiers.shift,
                mac: Icon(IconName::Shift),
                linux: Key("Shift"),
                windows: Key("Shift"),
            },
        ]
    };

    let filtered = table
        .into_iter()
        .filter(|modifier| modifier.enabled)
        .collect::<Vec<_>>();

    let platform_keys = filtered
        .into_iter()
        .map(move |modifier| match platform_style {
            PlatformStyle::Mac => Some(modifier.mac),
            PlatformStyle::Linux => Some(modifier.linux),
            PlatformStyle::Windows => Some(modifier.windows),
        });

    let separator = match platform_style {
        PlatformStyle::Mac => None,
        PlatformStyle::Linux => Some(KeyOrIcon::Plus),
        PlatformStyle::Windows => Some(KeyOrIcon::Plus),
    };

    let platform_keys = itertools::intersperse(platform_keys, separator.clone());

    platform_keys
        .chain(if modifiers.modified() && trailing_separator {
            Some(separator)
        } else {
            None
        })
        .flatten()
        .map(move |key_or_icon| match key_or_icon {
            KeyOrIcon::Key(key) => Key::new(key, color).size(size).into_any_element(),
            KeyOrIcon::Icon(icon) => KeyIcon::new(icon, color).size(size).into_any_element(),
            KeyOrIcon::Plus => "+".into_any_element(),
        })
}

#[derive(IntoElement)]
pub struct Key {
    key: SharedString,
    color: Option<Color>,
    size: Option<AbsoluteLength>,
}

impl RenderOnce for Key {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let single_char = self.key.len() == 1;
        let size = self
            .size
            .unwrap_or_else(|| TextSize::default().rems(cx).into());

        div()
            .py_0()
            .map(|this| {
                if single_char {
                    this.w(size).flex().flex_none().justify_center()
                } else {
                    this.px_0p5()
                }
            })
            .h(size)
            .text_size(size)
            .line_height(relative(1.))
            .text_color(self.color.unwrap_or(Color::Muted).color(cx))
            .child(self.key)
    }
}

impl Key {
    pub fn new(key: impl Into<SharedString>, color: Option<Color>) -> Self {
        Self {
            key: key.into(),
            color,
            size: None,
        }
    }

    pub fn size(mut self, size: impl Into<Option<AbsoluteLength>>) -> Self {
        self.size = size.into();
        self
    }
}

#[derive(IntoElement)]
pub struct KeyIcon {
    icon: IconName,
    color: Option<Color>,
    size: Option<AbsoluteLength>,
}

impl RenderOnce for KeyIcon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or(IconSize::Small.rems().into());

        Icon::new(self.icon)
            .size(IconSize::Custom(size.to_rems(window.rem_size())))
            .color(self.color.unwrap_or(Color::Muted))
    }
}

impl KeyIcon {
    pub fn new(icon: IconName, color: Option<Color>) -> Self {
        Self {
            icon,
            color,
            size: None,
        }
    }

    pub fn size(mut self, size: impl Into<Option<AbsoluteLength>>) -> Self {
        self.size = size.into();
        self
    }
}

/// Returns a textual representation of the key binding for the given [`Action`].
pub fn text_for_action(action: &dyn Action, window: &Window, cx: &App) -> Option<String> {
    let key_binding = window.highest_precedence_binding_for_action(action)?;
    Some(text_for_keybinding_keystrokes(key_binding.keystrokes(), cx))
}

pub fn text_for_keystrokes(keystrokes: &[Keystroke], cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    let vim_enabled = KeyBinding::is_vim_mode(cx);
    keystrokes
        .iter()
        .map(|keystroke| {
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                platform_style,
                vim_enabled,
            )
        })
        .join(" ")
}

pub fn text_for_keybinding_keystrokes(keystrokes: &[KeybindingKeystroke], cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    let vim_enabled = KeyBinding::is_vim_mode(cx);
    keystrokes
        .iter()
        .map(|keystroke| {
            keystroke_text(
                keystroke.modifiers(),
                keystroke.key(),
                platform_style,
                vim_enabled,
            )
        })
        .join(" ")
}

pub fn text_for_keystroke(modifiers: &Modifiers, key: &str, cx: &App) -> String {
    let platform_style = PlatformStyle::platform();
    keystroke_text(modifiers, key, platform_style, KeyBinding::is_vim_mode(cx))
}

/// Returns a textual representation of the given [`Keystroke`].
fn keystroke_text(
    modifiers: &Modifiers,
    key: &str,
    platform_style: PlatformStyle,
    vim_mode: bool,
) -> String {
    keystroke_parts(modifiers, key, platform_style, vim_mode).join("-")
}

/// Returns the names of the modifiers of the given [`Keystroke`] followed by
/// the name of its key.
fn keystroke_parts(
    modifiers: &Modifiers,
    key: &str,
    platform_style: PlatformStyle,
    vim_mode: bool,
) -> Vec<String> {
    let mut parts = Vec::new();

    if modifiers.function {
        match vim_mode {
            false => parts.push("Fn".to_string()),
            true => parts.push("fn".to_string()),
        }
    }

    if modifiers.control {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => parts.push("Control".to_string()),
            (PlatformStyle::Linux | PlatformStyle::Windows, false) => {
                parts.push("Ctrl".to_string())
            }
            (_, true) => parts.push("ctrl".to_string()),
        }
    }

    if modifiers.platform {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => parts.push("Command".to_string()),
            (PlatformStyle::Mac, true) => parts.push("cmd".to_string()),
            (PlatformStyle::Linux, false) => parts.push("Super".to_string()),
            (PlatformStyle::Linux, true) => parts.push("super".to_string()),
            (PlatformStyle::Windows, false) => parts.push("Win".to_string()),
            (PlatformStyle::Windows, true) => parts.push("win".to_string()),
        }
    }

    if modifiers.alt {
        match (platform_style, vim_mode) {
            (PlatformStyle::Mac, false) => parts.push("Option".to_string()),
            (PlatformStyle::Mac, true) => parts.push("option".to_string()),
            (PlatformStyle::Linux | PlatformStyle::Windows, false) => {
                parts.push("Alt".to_string())
            }
            (_, true) => parts.push("alt".to_string()),
        }
    }

    if modifiers.shift {
        match (platform_style, vim_mode) {
            (_, false) => parts.push("Shift".to_string()),
            (_, true) => parts.push("shift".to_string()),
        }
    }

    if vim_mode {
        parts.push(key.to_string())
    } else {
        let key = match key {
            "pageup" => "PageUp".to_string(),
            "pagedown" => "PageDown".to_string(),
            key => capitalize(key),
        };
        parts.push(key);
    }

    parts
}

impl Component for KeyBinding {
    fn scope() -> ComponentScope {
        ComponentScope::Typography
    }

    fn name() -> &'static str {
        "KeyBinding"
    }

    fn description() -> &'static str {
        "A component that displays a key binding, \
        supporting different platform styles and vim mode."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        fn keybinding(input: &str) -> KeyBinding {
            let keystrokes: Rc<[KeybindingKeystroke]> = input
                .split_whitespace()
                .filter_map(|chunk| Keystroke::parse(chunk).ok())
                .map(KeybindingKeystroke::from_keystroke)
                .collect::<Vec<_>>()
                .into();
            KeyBinding::from_keystrokes(keystrokes, false)
        }

        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Platform Styles",
                    vec![
                        single_example(
                            "Mac Style",
                            keybinding("cmd-s")
                                .platform_style(PlatformStyle::Mac)
                                .into_any_element(),
                        ),
                        single_example(
                            "Linux Style",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Linux)
                                .into_any_element(),
                        ),
                        single_example(
                            "Windows Style",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Windows)
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Vim Mode Style",
                    vec![
                        single_example(
                            "Simple",
                            keybinding("s")
                                .platform_style(PlatformStyle::Mac)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                        single_example(
                            "With Modifiers",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Linux)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                        single_example(
                            "With other special key",
                            keybinding("ctrl-escape")
                                .platform_style(PlatformStyle::Windows)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                    ],
                ),
            ])
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_for_keystroke() {
        let keystroke = Keystroke::parse("cmd-c").unwrap();
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Mac,
                false
            ),
            "Command-C".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Linux,
                false
            ),
            "Super-C".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Windows,
                false
            ),
            "Win-C".to_string()
        );

        let keystroke = Keystroke::parse("ctrl-alt-delete").unwrap();
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Mac,
                false
            ),
            "Control-Option-Delete".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Linux,
                false
            ),
            "Ctrl-Alt-Delete".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Windows,
                false
            ),
            "Ctrl-Alt-Delete".to_string()
        );

        let keystroke = Keystroke::parse("shift-pageup").unwrap();
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Mac,
                false
            ),
            "Shift-PageUp".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Linux,
                false,
            ),
            "Shift-PageUp".to_string()
        );
        assert_eq!(
            keystroke_text(
                &keystroke.modifiers,
                &keystroke.key,
                PlatformStyle::Windows,
                false
            ),
            "Shift-PageUp".to_string()
        );
    }
}
