use editor::Editor;
use gpui::{App, Entity, Subscription, WeakEntity};
use language::{Buffer, language_settings::LanguageSettings};
use ui::{Tooltip, prelude::*};
use workspace::{HideStatusItem, StatusBarButton, StatusItemView, item::ItemHandle};

/// Shows how the active buffer indents, as "Spaces: 4" or "Tab Size: 4".
#[derive(Default)]
pub struct IndentationIndicator {
    active_buffer: Option<WeakEntity<Buffer>>,
    _observe_active_editor: Option<Subscription>,
}

impl IndentationIndicator {
    fn update(&mut self, editor: Entity<Editor>, _: &mut Window, cx: &mut Context<Self>) {
        self.active_buffer = editor
            .read(cx)
            .active_buffer(cx)
            .map(|buffer| buffer.downgrade());
        cx.notify();
    }
}

impl Render for IndentationIndicator {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(buffer) = self
            .active_buffer
            .as_ref()
            .and_then(|buffer| buffer.upgrade())
        else {
            return div();
        };

        let settings = LanguageSettings::for_buffer(buffer.read(cx), cx);
        let tab_size = settings.tab_size.get();
        let text = if settings.hard_tabs {
            format!("Tab Size: {tab_size}")
        } else {
            format!("Spaces: {tab_size}")
        };

        div().child(
            StatusBarButton::new("indentation")
                .label(text.clone())
                .aria_label(format!("Indentation: {text}"))
                .tooltip(Tooltip::text("Indentation")),
        )
    }
}

impl StatusItemView for IndentationIndicator {
    fn set_active_pane_item(
        &mut self,
        active_pane_item: Option<&dyn ItemHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(editor) = active_pane_item.and_then(|item| item.downcast::<Editor>()) {
            self._observe_active_editor = Some(cx.observe_in(&editor, window, Self::update));
            self.update(editor, window, cx);
        } else {
            self.active_buffer = None;
            self._observe_active_editor = None;
        }
        cx.notify();
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        // There is no status bar setting for this item yet; adding one needs a
        // field in the settings crate.
        None
    }
}
