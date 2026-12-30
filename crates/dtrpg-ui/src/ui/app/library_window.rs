//! The library window: opening it, and opening it again after it is closed.

use gpui::*;
use gpui_kit::component::Root;
use rust_i18n::t;
use tracing::debug;

use super::window_bounds::restore_library_window_bounds;
use super::{CollectionsServiceFactory, ServiceFactory, save_library_window_bounds};
use crate::ui::views::root::LibraryRootView;

/// Handle to the library window and its root view, set once the window opens.
///
/// Lets app-level action fallbacks in [`setup`] (registered via `cx.on_action`,
/// which fire regardless of which element currently has keyboard focus) reach
/// the library window's state even when no element in its focus/dispatch path
/// owns the relevant `on_action` handler — see the
/// `ShowSettings`/`ShowActivity`/ `ShowAlertHistory`/`AddCollection` fallbacks
/// below.
pub(super) struct LibraryWindowHandle {
    pub(super) view:   Entity<LibraryRootView>,
    pub(super) window: WindowHandle<Root>,
}

impl Global for LibraryWindowHandle {}

/// Opens the library window in the unauthenticated state.
///
/// The window opens immediately. If `startup_api_key` is `Some`, the root view
/// kicks off a background re-authentication and transitions to authenticated on
/// success.
///
/// # Panics
///
/// Panics if the window cannot be opened or if `ServiceFactory` has not been
/// set.
pub fn open_library_window(startup_api_key: Option<String>, cx: &mut App) {
    let service = (cx.global::<ServiceFactory>().0)(None);
    let collections_service = (cx.global::<CollectionsServiceFactory>().0)(None);
    create_window(cx, move |window, cx| {
        LibraryRootView::new(window, cx, service, collections_service, startup_api_key)
    });
}

/// Brings the library window to the front, or opens it again if it was closed.
///
/// A reopened window shows the same controllers, so downloads and the loaded
/// catalog carry over.
pub fn show_library_window(cx: &mut App) {
    let current = |cx: &App| cx.try_global::<LibraryWindowHandle>().map(|h| h.window);
    focus_or_open(current, cx, |cx| {
        let Some(view) = cx.try_global::<LibraryWindowHandle>()
                           .map(|handle| handle.view.clone())
        else {
            return;
        };
        let session = view.read(cx).session();
        open_then_close(cx,
                        move |cx| {
                            create_window(cx, move |window, cx| {
                                LibraryRootView::attach(window, cx, session, None)
                            });
                        },
                        move |cx| view.update(cx, |view, cx| view.close_settings_window(cx)));
        cx.activate(true);
    });
}

/// Opens the replacement window before closing the old one. The other order
/// quits the app when the old one is the only window on screen.
fn open_then_close(cx: &mut App, open: impl FnOnce(&mut App), close: impl FnOnce(&mut App)) {
    open(cx);
    close(cx);
}

/// Activates the window `current` returns if it is still open, and otherwise
/// calls `open`.
///
/// Takes effect after the current update: the request can come from the window
/// itself, which cannot be updated while it is dispatching. `current` runs then
/// too, so that two requests in one update open one window.
pub(super) fn focus_or_open(current: impl FnOnce(&App) -> Option<WindowHandle<Root>> + 'static,
                            cx: &mut App, open: impl FnOnce(&mut App) + 'static) {
    cx.defer(move |cx| {
          if let Some(window) = current(cx)
             && window.update(cx, |_, window, _| window.activate_window())
                      .is_ok()
          {
              return;
          }
          open(cx);
      });
}

#[allow(clippy::expect_used)]
fn create_window(cx: &mut App,
                 build: impl FnOnce(&mut Window, &mut Context<LibraryRootView>) -> LibraryRootView
                 + 'static) {
    let window_bounds = restore_library_window_bounds(cx);
    debug!(?window_bounds, "opening library window");
    let (window, view) = gpui_kit::open_window(
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(t!("sidebar.app_name").to_string().into()),
                appears_transparent: true,
                // Vertically centers the traffic lights within
                // `title_bar_view::render_title_bar`'s 44px-tall custom
                // row — macOS's own default position assumes the
                // standard ~28px system title bar, which sits the
                // buttons noticeably above center in our taller row.
                traffic_light_position: Some(point(px(12.0), px(14.0))),
            }),
            window_bounds,
            // The title bar draws the window controls itself (see
            // `title_bar_view`), so ask X11 for client-side decorations as
            // Wayland already gives by default. The platform may decline, in
            // which case the title bar leaves the controls to the window
            // manager.
            #[cfg(target_os = "linux")]
            window_decorations: Some(WindowDecorations::Client),
            ..Default::default()
        },
        cx,
        |window, cx| {
            window.on_window_should_close(cx, move |window, _cx| {
                save_library_window_bounds(window);
                true
            });
            cx.new(|cx| build(window, cx))
        },
    )
    .expect("failed to open library window");
    // `gpui_kit::open_window` wraps `view` in a `Root` internally (see
    // `ui/views/root_view.rs`'s `Render` impl: `Root` composes the
    // dialog/sheet/notification layers on top of our view automatically),
    // so the window's actual root entity type is `Root`, not
    // `LibraryRootView` — downcast to recover a typed handle for
    // `AddCollection`'s dialog-opening path below.
    let window = window.downcast::<Root>()
                       .expect("open_window's root entity is always Root");
    cx.set_global(LibraryWindowHandle { view, window });
}

#[cfg(test)]
mod tests;
