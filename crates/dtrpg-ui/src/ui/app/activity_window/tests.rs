use gpui::{AppContext as _, Entity, TestAppContext};

use super::{ActivityWindowHandle, open_activity_window};
use crate::controllers::activity::ActivityController;
use crate::data::theme::LibriTheme;
use crate::ui::windows::activity::ActivityWindowView;

fn setup(cx: &mut TestAppContext) -> Entity<ActivityController> {
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(LibriTheme::default_theme());
          cx.new(|_| ActivityController::new())
      })
}

fn open(activity: &Entity<ActivityController>, cx: &mut TestAppContext) {
    cx.update(|cx| open_activity_window(activity.clone(), cx));
    cx.run_until_parked();
}

#[gpui::test]
fn asking_again_leaves_one_window(cx: &mut TestAppContext) {
    let activity = setup(cx);
    open(&activity, cx);
    open(&activity, cx);
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn asking_from_the_window_itself_leaves_one_window(cx: &mut TestAppContext) {
    let activity = setup(cx);
    open(&activity, cx);
    let window = cx.update(|cx| cx.global::<ActivityWindowHandle>().0);
    let asked = window.update(cx, |_, _, cx| open_activity_window(activity.clone(), cx));
    assert!(asked.is_ok());
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn a_closed_window_can_be_opened_again(cx: &mut TestAppContext) {
    let activity = setup(cx);
    open(&activity, cx);
    let window = cx.update(|cx| cx.global::<ActivityWindowHandle>().0);
    let closed = window.update(cx, |_, window, _| window.remove_window());
    assert!(closed.is_ok());
    cx.run_until_parked();
    open(&activity, cx);
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn progress_reaches_the_window(cx: &mut TestAppContext) {
    let activity = setup(cx);
    let view: Entity<ActivityWindowView> =
        cx.update(|cx| cx.new(|cx| ActivityWindowView::new(activity.clone(), cx)));
    let id = activity.update(cx, |a, cx| a.start("Book", None, cx));
    activity.update(cx, |a, cx| a.update_progress(id, 0.5, cx));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
            assert_eq!(view.snapshot().items[0].progress, Some(0.5));
        });
}
