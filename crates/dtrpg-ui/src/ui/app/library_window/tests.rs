use std::cell::Cell;
use std::rc::Rc;

use dtrpg_core::platform::PlatformKind;
use gpui::{
    App, AppContext as _, Empty, Global, MenuItem, TestAppContext, WindowHandle, WindowOptions,
};
use gpui_kit::component::Root;

use super::{focus_or_open, open_then_close};
use crate::ui::actions::ShowLibrary;
use crate::ui::app::{ViewMenuState, build_menus_for};

fn add_window(cx: &mut App) -> WindowHandle<Root> {
    match cx.open_window(WindowOptions::default(), |window, cx| {
                let view = cx.new(|_| Empty);
                cx.new(|cx| Root::new(view, window, cx))
            }) {
        Ok(window) => window,
        Err(e) => panic!("test window: {e}"),
    }
}

fn window(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.update(gpui_kit::component::init);
    cx.update(add_window)
}

/// Asks for `existing`, and returns how many times a new window was opened.
fn opened(existing: WindowHandle<Root>, cx: &mut TestAppContext) -> u32 {
    let count = Rc::new(Cell::new(0));
    let counter = Rc::clone(&count);
    cx.update(|cx| {
          focus_or_open(move |_| Some(existing),
                        cx,
                        move |_| counter.set(counter.get() + 1));
      });
    cx.run_until_parked();
    count.get()
}

#[gpui::test]
fn a_closed_window_is_opened_again(cx: &mut TestAppContext) {
    let library = window(cx);
    let closed = library.update(cx, |_, window, _| window.remove_window());
    assert!(closed.is_ok());
    cx.run_until_parked();
    assert_eq!(opened(library, cx), 1);
}

#[gpui::test]
fn an_open_window_is_not_opened_twice(cx: &mut TestAppContext) {
    let library = window(cx);
    assert_eq!(opened(library, cx), 0);
}

/// The window the test's "library" currently is.
struct Current(WindowHandle<Root>);

impl Global for Current {}

#[gpui::test]
fn two_requests_in_one_update_open_one_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::init);
    cx.update(|cx| {
          for _ in 0..2 {
              focus_or_open(|cx| cx.try_global::<Current>().map(|c| c.0),
                            cx,
                            |cx| {
                                let window = add_window(cx);
                                cx.set_global(Current(window));
                            });
          }
      });
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn replacing_the_only_window_never_leaves_none(cx: &mut TestAppContext) {
    let settings = window(cx);
    let emptied = Rc::new(Cell::new(false));
    let seen = Rc::clone(&emptied);
    let _watch = cx.update(|cx| {
                       cx.on_window_closed(move |cx, _| {
                             seen.set(seen.get() || cx.windows().is_empty());
                         })
                   });
    cx.update(|cx| {
          open_then_close(cx,
                          |cx| {
                              add_window(cx);
                          },
                          |cx| {
                              let closed =
                                  settings.update(cx, |_, window, _| window.remove_window());
                              assert!(closed.is_ok());
                          });
      });
    cx.run_until_parked();
    assert!(!emptied.get());
    assert_eq!(cx.windows().len(), 1);
}

#[test]
fn every_platform_offers_the_library_in_the_window_menu() {
    for kind in [PlatformKind::MacOs,
                 PlatformKind::Windows,
                 PlatformKind::Linux]
    {
        let offered = build_menus_for(kind, &ViewMenuState::default())
            .iter()
            .flat_map(|menu| &menu.items)
            .any(|item| {
                matches!(item, MenuItem::Action { action, .. }
                         if action.as_any().is::<ShowLibrary>())
            });
        assert!(offered);
    }
}
