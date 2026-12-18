//! The end of a tab, which shows its close button or, for a panel with unsaved changes, a dot.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::mark::CROSS;

use crate::PanelId;
use crate::view::area::Area;

/// Shows the close button of `panel`'s tab, or its unsaved-changes dot.
///
/// Both share one cell, and the style sheet decides which one shows. The button always shows on the
/// active tab and on hover elsewhere. The dot shows on a modified tab until the tab is hovered, as
/// in VS Code.
#[component]
pub fn CloseSlot(area: Area, panel: PanelId) -> impl IntoView {
    let dock = area.dock;
    let host = dock.host().expect("a dock area has a host");
    let closable = {
        let host = host.clone();
        move || (host.closable)(panel)
    };
    let label = move || format!("Close {}", (host.title)(panel));

    view! {
        box(class = "zd-tab__end", attr:data-closable = move || Some(if closable() { "true" } else { "false" }.to_owned())) {
            box(class = "zd-tab__dot", a11y:hidden = true)
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "zd-control zd-tab__close",
                attr:tabindex = "-1",
                a11y:label = label,
                on:pointer_down = move |ev: &mut EventCx<'_, events::PointerDown>| {
                    // The tab's own press would start a drag; a middle click still closes.
                    if ev.button == Some(PointerButton::Primary) {
                        ev.stop_propagation();
                    }
                },
                on:click = move |_: &mut EventCx<'_, events::Click>| dock.request_close(panel)
            ) {
                Icon(icon = CROSS, size = IconSize::Sm)
            }
        }
    }
}
