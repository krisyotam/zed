use gpui::{Anchor, App, Context, Entity, Subscription, WeakEntity};
use project::{Project, git_store::GitStoreEvent};
use ui::{PopoverMenu, Tooltip, prelude::*};
use workspace::{HideStatusItem, StatusBarButton, StatusItemView, Workspace, item::ItemHandle};

use crate::git_picker::{self, GitPickerTab};

const MAX_BRANCH_NAME_LENGTH: usize = 40;
const MAX_SHORT_SHA_LENGTH: usize = 7;

/// The checked out branch of the active repository. A `*` follows the name
/// when the working tree has unstaged changes and a `+` when the index has
/// staged changes. Clicking it opens the branch picker.
pub struct BranchStatus {
    project: Entity<Project>,
    workspace: WeakEntity<Workspace>,
    _subscription: Subscription,
}

impl BranchStatus {
    pub fn new(workspace: &Workspace, cx: &mut Context<Self>) -> Self {
        let project = workspace.project().clone();
        let git_store = project.read(cx).git_store().clone();
        let subscription = cx.subscribe(&git_store, |_, _, event, cx| match event {
            GitStoreEvent::ActiveRepositoryChanged(_)
            | GitStoreEvent::RepositoryUpdated(_, _, true)
            | GitStoreEvent::RepositoryAdded
            | GitStoreEvent::RepositoryRemoved(_) => cx.notify(),
            _ => {}
        });

        Self {
            project,
            workspace: workspace.weak_handle(),
            _subscription: subscription,
        }
    }
}

impl Render for BranchStatus {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(repository) = self.project.read(cx).active_repository(cx) else {
            return div();
        };

        let (branch_name, is_detached_head, has_unstaged_changes, has_staged_changes) = {
            let repository = repository.read(cx);
            let branch_name = repository
                .branch
                .as_ref()
                .map(|branch| util::truncate_and_trailoff(branch.name(), MAX_BRANCH_NAME_LENGTH))
                .or_else(|| {
                    repository.head_commit.as_ref().map(|commit| {
                        commit
                            .sha
                            .chars()
                            .take(MAX_SHORT_SHA_LENGTH)
                            .collect::<String>()
                    })
                });
            let summary = repository.status_summary();
            let unstaged = summary.worktree;
            let staged = summary.index;
            (
                branch_name,
                repository.branch.is_none(),
                unstaged.added + unstaged.modified + unstaged.deleted + summary.untracked > 0,
                staged.added + staged.modified + staged.deleted > 0,
            )
        };
        let Some(branch_name) = branch_name else {
            return div();
        };

        let label = format!(
            "{branch_name}{}{}",
            if has_unstaged_changes { "*" } else { "" },
            if has_staged_changes { "+" } else { "" },
        );
        let tooltip_meta = if is_detached_head {
            format!("Detached HEAD: {branch_name}")
        } else {
            format!("Currently Checked Out: {branch_name}")
        };
        let workspace = self.workspace.clone();

        div().child(
            PopoverMenu::new("status-bar-branch-menu")
                .menu(move |window, cx| {
                    Some(git_picker::popover(
                        workspace.clone(),
                        Some(repository.clone()),
                        GitPickerTab::Branches,
                        rems(34.),
                        window,
                        cx,
                    ))
                })
                .anchor(Anchor::BottomLeft)
                .trigger_with_tooltip(
                    StatusBarButton::new("status-bar-branch")
                        .icon(IconName::GitBranch)
                        .label(label)
                        .tab_index(0isize)
                        .aria_label(format!("Branch: {branch_name}")),
                    move |_window, cx| {
                        Tooltip::with_meta(
                            "Branch & Stash",
                            Some(&zed_actions::git::Branch),
                            tooltip_meta.clone(),
                            cx,
                        )
                    },
                ),
        )
    }
}

impl StatusItemView for BranchStatus {
    fn set_active_pane_item(
        &mut self,
        _active_pane_item: Option<&dyn ItemHandle>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        // There is no status bar setting for the branch yet; adding one needs
        // a field in the settings crate. The item disappears on its own when
        // the project has no repository.
        None
    }
}
