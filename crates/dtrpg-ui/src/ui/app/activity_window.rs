//! Activity window creation. At most one is open at a time.

use gpui::{
    App, AppContext as _, Entity, Global, TitlebarOptions, WindowBounds, WindowHandle,
    WindowOptions, px, size,
};
use gpui_kit::component::Root;
use rust_i18n::t;

use crate::controllers::activity::ActivityController;
use crate::ui::windows::activity::ActivityWindowView;

/// The activity window, if one has been opened. It may since have been closed.
struct ActivityWindowHandle(WindowHandle<Root>);

impl Global for ActivityWindowHandle {}

/// Opens the activity window, or brings the open one to the front.
///
/// Takes effect after the current update: the request can come from the
/// activity window itself, which cannot be updated while it is dispatching.
pub fn open_activity_window(activity: Entity<ActivityController>, cx: &mut App) {
    cx.defer(move |cx| {
          let open = cx.try_global::<ActivityWindowHandle>()
                       .map(|handle| handle.0);
          if let Some(window) = open
             && window.update(cx, |_, window, _| window.activate_window())
                      .is_ok()
          {
              return;
          }
          create_window(activity, cx);
      });
}

#[allow(clippy::expect_used)]
fn create_window(activity: Entity<ActivityController>, cx: &mut App) {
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
    let (window, _view) = gpui_kit::open_window(options, cx, move |_window, cx| {
                              cx.new(|cx| ActivityWindowView::new(activity, cx))
                          }).expect("failed to open activity window");
    // `gpui_kit::open_window` wraps the view in a `Root`.
    let window = window.downcast::<Root>()
                       .expect("open_window's root entity is always Root");
    cx.set_global(ActivityWindowHandle(window));
}

#[cfg(test)]
mod tests;
