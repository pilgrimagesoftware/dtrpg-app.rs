use std::cell::Cell;
use std::rc::Rc;

use gpui::{AppContext as _, Empty, Task, TestAppContext, WindowHandle, px, size};
use gpui_kit::component::Root;

use super::WindowSlot;

fn window(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.update(gpui_kit::component::init);
    cx.open_window(size(px(100.), px(100.)), |window, cx| {
          let view = cx.new(|_| Empty);
          Root::new(view, window, cx)
      })
}

/// Asks `slot` to show, and counts the times a window had to be opened.
fn show(slot: &WindowSlot, opens: &Rc<Cell<u32>>, window: WindowHandle<Root>, cx: &mut gpui::App) {
    let opens = Rc::clone(opens);
    slot.show(cx, move |_| {
            opens.set(opens.get() + 1);
            Task::ready(Ok(window))
        });
}

#[gpui::test]
fn two_requests_in_one_update_open_one_window(cx: &mut TestAppContext) {
    let window = window(cx);
    let (slot, opens) = (WindowSlot::default(), Rc::default());
    cx.update(|cx| {
          show(&slot, &opens, window, cx);
          show(&slot, &opens, window, cx);
      });
    cx.run_until_parked();
    assert_eq!(opens.get(), 1);
}

#[gpui::test]
fn a_closed_window_is_opened_again(cx: &mut TestAppContext) {
    let window = window(cx);
    let (slot, opens) = (WindowSlot::default(), Rc::default());
    cx.update(|cx| show(&slot, &opens, window, cx));
    cx.run_until_parked();
    cx.update(|cx| assert!(slot.close(cx)));
    cx.update(|cx| show(&slot, &opens, window, cx));
    cx.run_until_parked();
    assert_eq!(opens.get(), 2);
}

#[gpui::test]
fn closing_before_the_window_is_up_removes_it(cx: &mut TestAppContext) {
    let window = window(cx);
    let slot = WindowSlot::default();
    let closer = slot.clone();
    cx.update(|cx| {
          slot.show(cx, move |cx| {
                  cx.defer(move |cx| assert!(closer.close(cx)));
                  cx.spawn(async move |_| Ok(window))
              });
      });
    cx.run_until_parked();
    assert!(window.update(cx, |_, _, _| ()).is_err());
}

#[gpui::test]
fn focusing_brings_an_open_window_forward(cx: &mut TestAppContext) {
    let first = window(cx);
    let slot = WindowSlot::default();
    cx.update(|cx| slot.show(cx, move |_| Task::ready(Ok(first))));
    cx.run_until_parked();
    let second = window(cx);
    cx.update(|cx| {
          second.update(cx, |_, window, _| window.activate_window())
                .ok();
          slot.focus(cx);
      });
    cx.run_until_parked();
    cx.update(|cx| assert_eq!(cx.active_window(), Some(first.into())));
}
