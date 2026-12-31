//! About-window creation.

use super::*;

/// Opens the About window as a separate, non-modal window (matching Knot's
/// and Fernrohr's About window) rather than a dialog overlaid on the main
/// library window.
pub fn open_about_window(cx: &mut App) -> Opened {
    let window_size = Size { width:  px(320.),
                             height: px(260.), };
    let opened =
        gpui_kit::open_window(WindowOptions { // Same chrome pattern as
                                              // `open_settings_window`: hide
                                              // the native title text but keep
                                              // the macOS traffic lights, and
                                              // disable minimize/resize since
                                              // the content is fixed and
                                              // doesn't scroll.
                                              titlebar:
                                                  Some(TitlebarOptions { appears_transparent:
                                                                             true,
                                                                         ..Default::default() }),
                                              window_bounds:
                                                  Some(WindowBounds::centered(None,
                                                                              window_size,
                                                                              cx)),
                                              is_resizable: false,
                                              is_minimizable: false,
                                              ..Default::default() },
                              cx,
                              move |window, cx| cx.new(|cx| AboutWindowView::new(window, cx)));
    rooted(opened, cx, |_, _, _| {})
}
