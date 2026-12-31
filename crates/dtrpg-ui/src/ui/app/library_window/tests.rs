use std::cell::Cell;
use std::rc::Rc;

use dtrpg_core::platform::PlatformKind;
use gpui::{AppContext as _, Empty, MenuItem, TestAppContext, WindowHandle, px, size};
use gpui_kit::component::Root;

use super::{close_after, on_failure};
use crate::ui::actions::ShowLibrary;
use crate::ui::app::{ViewMenuState, build_menus_for};

fn window(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.open_window(size(px(100.), px(100.)), |window, cx| {
          let view = cx.new(|_| Empty);
          Root::new(view, window, cx)
      })
}

#[gpui::test]
fn replacing_the_only_window_never_leaves_none(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::init);
    let settings = window(cx);
    let emptied = Rc::new(Cell::new(false));
    let seen = Rc::clone(&emptied);
    let _watch = cx.update(|cx| {
                       cx.on_window_closed(move |cx, _| {
                             seen.set(seen.get() || cx.windows().is_empty());
                         })
                   });
    cx.update(|cx| {
          let options = gpui::WindowOptions::default();
          let replacement = gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Empty));
          let replacement = super::rooted(replacement, cx, |_, _, _| {});
          close_after(replacement, cx, move |cx| {
              let closed = settings.update(cx, |_, window, _| window.remove_window());
              assert!(closed.is_ok());
          }).detach();
      });
    cx.run_until_parked();
    assert!(!emptied.get());
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn a_window_that_does_not_open_runs_the_failure_step(cx: &mut TestAppContext) {
    let failed = Rc::new(Cell::new(false));
    let seen = Rc::clone(&failed);
    cx.update(|cx| {
          let opened = gpui::Task::ready(Err(gpui::private::anyhow::anyhow!("no display")));
          on_failure(opened, cx, move |_| seen.set(true)).detach();
      });
    cx.run_until_parked();
    assert!(failed.get());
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
