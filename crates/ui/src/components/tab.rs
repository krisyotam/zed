use std::cmp::Ordering;

use gpui::{AnyElement, IntoElement, Stateful};
use smallvec::SmallVec;

use crate::Chrome;
use crate::prelude::*;

/// Space between the tab's leading edge and its first child.
const TAB_EDGE_PADDING: Pixels = px(10.);
/// Width of the area that holds the close button, with room on either side of it.
const END_SLOT_WIDTH: Pixels = px(28.);
const START_SLOT_GAP: Pixels = px(6.);

/// The position of a [`Tab`] within a list of tabs.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TabPosition {
    /// The tab is first in the list.
    First,

    /// The tab is in the middle of the list (i.e., it is not the first or last tab).
    ///
    /// The [`Ordering`] is where this tab is positioned with respect to the selected tab.
    Middle(Ordering),

    /// The tab is last in the list.
    Last,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TabCloseSide {
    Start,
    End,
}

#[derive(IntoElement, RegisterComponent)]
pub struct Tab {
    div: Stateful<Div>,
    selected: bool,
    close_side: TabCloseSide,
    start_slot: Option<AnyElement>,
    end_slot: Option<AnyElement>,
    children: SmallVec<[AnyElement; 2]>,
}

impl Tab {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            div: div()
                .id(id.clone())
                .debug_selector(|| format!("TAB-{}", id)),
            selected: false,
            close_side: TabCloseSide::End,
            start_slot: None,
            end_slot: None,
            children: SmallVec::new(),
        }
    }

    pub fn close_side(mut self, close_side: TabCloseSide) -> Self {
        self.close_side = close_side;
        self
    }

    pub fn start_slot<E: IntoElement>(mut self, element: impl Into<Option<E>>) -> Self {
        self.start_slot = element.into().map(IntoElement::into_any_element);
        self
    }

    pub fn end_slot<E: IntoElement>(mut self, element: impl Into<Option<E>>) -> Self {
        self.end_slot = element.into().map(IntoElement::into_any_element);
        self
    }

    /// Height of a header row that sits beside a tab bar, less its bottom border.
    pub fn content_height(_cx: &App) -> Pixels {
        Chrome::TAB_BAR_HEIGHT - px(1.)
    }

    pub fn container_height(_cx: &App) -> Pixels {
        Chrome::TAB_BAR_HEIGHT
    }
}

impl InteractiveElement for Tab {
    fn interactivity(&mut self) -> &mut gpui::Interactivity {
        self.div.interactivity()
    }
}

impl StatefulInteractiveElement for Tab {}

impl Toggleable for Tab {
    fn toggle_state(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl ParentElement for Tab {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for Tab {
    #[allow(refining_impl_trait)]
    fn render(self, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (text_color, tab_background) = if self.selected {
            (
                cx.theme().colors().text,
                cx.theme().colors().tab_active_background,
            )
        } else {
            (
                Chrome::inactive_tab_foreground(cx),
                cx.theme().colors().tab_inactive_background,
            )
        };
        let divider = Chrome::divider(cx);

        let start_slot = self.start_slot.map(|start_slot| {
            h_flex()
                .flex_none()
                .map(|this| match self.close_side {
                    TabCloseSide::End => this.mr(START_SLOT_GAP),
                    TabCloseSide::Start => this.ml(START_SLOT_GAP),
                })
                .child(start_slot)
        });

        let end_slot = h_flex()
            .flex_none()
            .h_full()
            .w(END_SLOT_WIDTH)
            .justify_center()
            .children(self.end_slot);

        let content = h_flex()
            .group("")
            .relative()
            .h_full()
            .text_color(text_color)
            .map(|this| match self.close_side {
                TabCloseSide::End => this
                    .pl(TAB_EDGE_PADDING)
                    .children(start_slot)
                    .children(self.children)
                    .child(end_slot),
                TabCloseSide::Start => this
                    .pr(TAB_EDGE_PADDING)
                    .child(end_slot)
                    .children(self.children)
                    .children(start_slot),
            });

        // The tab bar draws its bottom border behind the tabs, so every tab
        // except the active one redraws it to let the active tab open into
        // the editor below.
        let bottom_border = (!self.selected).then(|| {
            div()
                .absolute()
                .left_0()
                .bottom_0()
                .w_full()
                .h(px(1.))
                .bg(divider)
        });

        self.div
            .relative()
            .flex_none()
            .h(Chrome::TAB_BAR_HEIGHT)
            .bg(tab_background)
            .border_r_1()
            .border_color(divider)
            .cursor_pointer()
            .child(content)
            .children(bottom_border)
    }
}

impl Component for Tab {
    fn scope() -> ComponentScope {
        ComponentScope::Navigation
    }

    fn description() -> &'static str {
        "A tab component that can be used in a tabbed interface, \
        supporting different positions and states."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![example_group_with_title(
                "Variations",
                vec![
                    single_example(
                        "Default",
                        Tab::new("default").child("Default Tab").into_any_element(),
                    ),
                    single_example(
                        "Selected",
                        Tab::new("selected")
                            .toggle_state(true)
                            .child("Selected Tab")
                            .into_any_element(),
                    ),
                    single_example(
                        "Close On Start",
                        Tab::new("close_on_start")
                            .close_side(TabCloseSide::Start)
                            .child("Close On Start")
                            .into_any_element(),
                    ),
                ],
            )])
            .into_any_element()
    }
}
