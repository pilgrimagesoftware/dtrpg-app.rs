use std::cell::Cell;
use std::rc::Rc;

use dtrpg_core::platform::PlatformKind;
use gpui::{AppContext as _, Empty, MenuItem, TestAppContext, WindowHandle};
use gpui_kit::component::Root;

use super::focus_or_open;
use crate::ui::actions::ShowLibrary;
use crate::ui::app::{ViewMenuState, build_menus_for};

fn window(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.update(gpui_kit::component::init);
    cx.add_window(|window, cx| {
          let view = cx.new(|_| Empty);
          Root::new(view, window, cx)
      })
}

/// Asks for `existing`, and returns how many times a new window was opened.
fn opened(existing: WindowHandle<Root>, cx: &mut TestAppContext) -> u32 {
    let count = Rc::new(Cell::new(0));
    let counter = Rc::clone(&count);
    cx.update(|cx| focus_or_open(Some(existing), cx, move |_| counter.set(counter.get() + 1)));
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
