//! Cover-viewer window creation.

use dtrpg_core::data::library::LibraryItem;
use gpui::{
    App, AppContext as _, Entity, Pixels, Size, TitlebarOptions, WindowBounds, WindowOptions, px,
};

use super::window_slot::{Opened, rooted};
use crate::controllers::library::LibraryController;
use crate::ui::views::cover_viewer::CoverViewerView;

/// The smallest the viewer can be resized to.
const MIN_SIZE: Size<Pixels> = Size { width:  px(240.),
                                      height: px(320.), };

/// Opens a window that shows `item`'s cover as large as the window allows.
///
/// The window follows `controller`, so the full-size image appears as soon as
/// it has been fetched.
pub fn open_cover_viewer_window(item: LibraryItem, controller: Entity<LibraryController>,
                                cx: &mut App)
                                -> Opened {
    let window_size = Size { width:  px(640.),
                             height: px(900.), };
    let title = item.title.to_string();
    let opened =
        gpui_kit::open_window(WindowOptions { titlebar:
                                                  Some(TitlebarOptions { title:
                                                                             Some(title.into()),
                                                                         ..Default::default() }),
                                              window_bounds:
                                                  Some(WindowBounds::centered(None,
                                                                              window_size,
                                                                              cx)),
                                              window_min_size: Some(MIN_SIZE),
                                              ..Default::default() },
                              cx,
                              move |window, cx| {
                                  cx.new(|cx| CoverViewerView::new(item, controller, window, cx))
                              });
    rooted(opened, cx, |_, _, _| {})
}
