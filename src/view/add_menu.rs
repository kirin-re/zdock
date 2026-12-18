//! The `+` button at the end of a group's tabs, opening the host's new-tab menu.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::mark::PLUS;

use crate::model::tree::NodeId;
use crate::view::area::Area;

/// Shows the hover-revealed `+` button for group `id` when the host supplies [`DockHost::add_menu`].
///
/// [`DockHost::add_menu`]: crate::DockHost::add_menu
#[component]
pub fn AddTabMenu(area: Area, id: NodeId) -> impl IntoView {
    let dock = area.dock;
    let shown = move || dock.arranged.with(|a| a.group(id).map(|g| g.active));
    let open = Binding::controlled(
        Signal::derive_local(move || dock.add_menu_group.get() == Some(id)),
        move |is_open| {
            dock.add_menu_group.update(|slot| {
                if is_open {
                    *slot = Some(id);
                } else if *slot == Some(id) {
                    *slot = None;
                }
            });
        },
    );
    view! {
        row(
            class = "zd-tab-add-slot",
            on:pointer_down = |ev: &mut EventCx<'_, events::PointerDown>| ev.stop_propagation()
        ) {
            DropdownMenu(open = open) {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "zd-control zd-tab-add",
                    a11y:label = "New tab"
                ) {
                    Icon(icon = PLUS, size = IconSize::Sm)
                }
                DropdownMenuContent(class = "zd-menu") {
                    {move || {
                        let panel = shown()?;
                        let menu = dock.host()?.add_menu.clone()?;
                        Some((menu)(panel))
                    }}
                }
            }
        }
    }
}
