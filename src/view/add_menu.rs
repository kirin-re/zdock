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
    view! {
        row(
            class = "zd-tab-add-slot",
            on:pointer_down = |ev: &mut EventCx<'_, events::PointerDown>| ev.stop_propagation()
        ) {
            DropdownMenu {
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
