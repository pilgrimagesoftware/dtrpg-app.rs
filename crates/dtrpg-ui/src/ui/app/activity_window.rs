//! Activity window creation. At most one is open at a time.

use gpui::{
    App, AppContext as _, Entity, Global, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use rust_i18n::t;

use super::window_slot::{Opened, WindowSlot, rooted};
use crate::controllers::activity::ActivityController;
use crate::ui::windows::activity::ActivityWindowView;

/// The activity window's place.
#[derive(Default)]
struct ActivityWindow(WindowSlot);

impl Global for ActivityWindow {}

/// Opens the activity window, or brings the open one to the front.
pub fn open_activity_window(activity: Entity<ActivityController>, cx: &mut App) {
    let slot = cx.default_global::<ActivityWindow>().0.clone();
    slot.show(cx, move |cx| create_window(activity, cx));
}

fn create_window(activity: Entity<ActivityController>, cx: &mut App) -> Opened {
    let options =
        WindowOptions { titlebar: Some(TitlebarOptions { title:
                                                             Some(t!("activity.title").to_string()
                                                                                      .into()),
                                                         ..Default::default() }),
                        window_bounds: Some(WindowBounds::centered(None,
                                                                   size(px(420.), px(480.)),
                                                                   cx)),
                        window_min_size: Some(size(px(320.), px(200.))),
                        ..Default::default() };
    let opened = gpui_kit::open_window(options, cx, move |_window, cx| {
        cx.new(|cx| ActivityWindowView::new(activity, cx))
    });
    rooted(opened, cx, |_, _, _| {})
}

#[cfg(test)]
mod tests;
