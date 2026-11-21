use gpui::{
    App, Context, Empty, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString,
    Subscription, Window,
};
use project::Project;
use settings::Settings;
use ui::{Tooltip, prelude::*};
use util::paths::PathStyle;

use crate::{
    HideStatusItem, StatusItemView, Workspace, item::ItemHandle, status_bar::StatusBarButton,
    workspace_settings::StatusBarSettings,
};

pub struct ActiveFileName {
    project_path: Option<SharedString>,
    full_path: Option<SharedString>,
}

impl ActiveFileName {
    pub fn new() -> Self {
        Self {
            project_path: None,
            full_path: None,
        }
    }
}

impl Render for ActiveFileName {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !StatusBarSettings::get_global(cx).show_active_file {
            return Empty.into_any_element();
        }

        let Some(project_path) = self.project_path.clone() else {
            return Empty.into_any_element();
        };

        let tooltip_text = self
            .full_path
            .clone()
            .unwrap_or_else(|| project_path.clone());

        div()
            .child(
                StatusBarButton::new("active-file-name-button")
                    .label(project_path)
                    .tooltip(Tooltip::text(tooltip_text)),
            )
            .into_any_element()
    }
}

impl EventEmitter<crate::ToolbarItemEvent> for ActiveFileName {}

impl StatusItemView for ActiveFileName {
    fn set_active_pane_item(
        &mut self,
        active_pane_item: Option<&dyn ItemHandle>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(item) = active_pane_item {
            self.project_path = item
                .project_path(cx)
                .map(|path| path.path.display(PathStyle::local()).into_owned().into());
            self.full_path = item.tab_tooltip_text(cx);
        } else {
            self.project_path = None;
            self.full_path = None;
        }
        cx.notify();
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        Some(HideStatusItem::new(|settings| {
            settings.status_bar.get_or_insert_default().show_active_file = Some(false);
        }))
    }
}

/// The name of the project's first folder, shown as plain text the way Cursor
/// shows the workspace name.
pub struct ProjectName {
    project: Entity<Project>,
    _subscription: Subscription,
}

impl ProjectName {
    pub fn new(workspace: &Workspace, cx: &mut Context<Self>) -> Self {
        let project = workspace.project().clone();
        let subscription = cx.subscribe(&project, |_, _, event, cx| {
            if matches!(
                event,
                project::Event::WorktreeAdded(_)
                    | project::Event::WorktreeRemoved(_)
                    | project::Event::WorktreeOrderChanged
            ) {
                cx.notify();
            }
        });

        Self {
            project,
            _subscription: subscription,
        }
    }
}

impl Render for ProjectName {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self
            .project
            .read(cx)
            .visible_worktrees(cx)
            .next()
            .and_then(|worktree| {
                worktree
                    .read(cx)
                    .root_name()
                    .file_name()
                    .map(|name| SharedString::from(name.to_string()))
            });

        let Some(name) = name else {
            return Empty.into_any_element();
        };

        StatusBarButton::new("project-name")
            .label(name)
            .into_any_element()
    }
}

impl StatusItemView for ProjectName {
    fn set_active_pane_item(
        &mut self,
        _active_pane_item: Option<&dyn ItemHandle>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        // There is no status bar setting for the project name yet; adding one
        // needs a field in the settings crate.
        None
    }
}
