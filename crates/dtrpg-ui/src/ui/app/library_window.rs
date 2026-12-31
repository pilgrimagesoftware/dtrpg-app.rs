//! The library window: opening it, and opening it again after it is closed.

use gpui::*;
use gpui_kit::component::Root;
use rust_i18n::t;
use tracing::{debug, error};

use super::window_bounds::restore_library_window_bounds;
use super::window_slot::{Opened, WindowSlot, rooted};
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

/// The library window's place, which also covers one still opening.
#[derive(Default)]
struct LibrarySlot(WindowSlot);

impl Global for LibrarySlot {}

fn library_slot(cx: &mut App) -> WindowSlot {
    cx.default_global::<LibrarySlot>().0.clone()
}

/// Opens the library window in the unauthenticated state.
///
/// The window opens immediately. If `startup_api_key` is `Some`, the root view
/// kicks off a background re-authentication and transitions to authenticated on
/// success.
///
/// Quits the app if the window cannot be opened, rather than leaving a process
/// with no window.
///
/// # Panics
///
/// Panics if `ServiceFactory` has not been set.
pub fn open_library_window(startup_api_key: Option<String>, cx: &mut App) {
    let service = (cx.global::<ServiceFactory>().0)(None);
    let collections_service = (cx.global::<CollectionsServiceFactory>().0)(None);
    library_slot(cx).show(cx, move |cx| {
                        let opened = create_window(cx, move |window, cx| {
                            LibraryRootView::new(window,
                                                 cx,
                                                 service,
                                                 collections_service,
                                                 startup_api_key)
                        });
                        on_failure(opened, cx, |cx| cx.quit())
                    });
}

/// Brings the library window to the front, or opens it again if it was closed.
///
/// A reopened window shows the same controllers, so downloads and the loaded
/// catalog carry over.
pub fn show_library_window(cx: &mut App) {
    let Some(view) = cx.try_global::<LibraryWindowHandle>()
                       .map(|handle| handle.view.clone())
    else {
        return;
    };
    library_slot(cx).show(cx, move |cx| {
                        let session = view.read(cx).session();
                        let opened = create_window(cx, move |window, cx| {
                            LibraryRootView::attach(window, cx, session, None)
                        });
                        cx.activate(true);
                        close_after(opened, cx, move |cx| {
                            view.update(cx, |view, cx| view.close_settings_window(cx));
                        })
                    });
}

/// Runs `failed` if the window does not open.
fn on_failure(opened: Opened, cx: &mut App, failed: impl FnOnce(&mut App) + 'static) -> Opened {
    cx.spawn(async move |cx| {
          let result = opened.await;
          if let Err(e) = &result {
              error!("startup window did not open: {e:#}");
              cx.update(failed);
          }
          result
      })
}

/// Closes the old window once the replacement is open. The other order quits
/// the app when the old one is the only window on screen.
fn close_after(opened: Opened, cx: &mut App, close: impl FnOnce(&mut App) + 'static) -> Opened {
    cx.spawn(async move |cx| {
          let window = opened.await?;
          cx.update(close);
          Ok(window)
      })
}

fn create_window(cx: &mut App,
                 build: impl FnOnce(&mut Window, &mut Context<LibraryRootView>) -> LibraryRootView
                 + 'static)
                 -> Opened {
    let window_bounds = restore_library_window_bounds(cx);
    debug!(?window_bounds, "opening library window");
    let opened = gpui_kit::open_window(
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
    );
    // `Root` composes the dialog, sheet and notification layers over our view,
    // so it is the window's root entity type.
    rooted(opened, cx, |window, view, cx| {
        cx.set_global(LibraryWindowHandle { view, window });
    })
}

#[cfg(test)]
mod tests;
