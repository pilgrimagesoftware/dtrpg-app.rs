//! Where a secondary window lives. Windows open asynchronously, so a window
//! that has been asked for but is not up yet has to count too, or a second
//! request opens a duplicate.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyWindowHandle, App, Entity, Render, Task, WindowHandle, private::anyhow};
use gpui_kit::component::Root;
use tracing::error;

/// A window opened through `gpui_kit`, with its handle typed to the `Root`
/// that wraps the view.
pub type Opened = Task<anyhow::Result<WindowHandle<Root>>>;

#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Closed,
    Opening,
    Open(WindowHandle<Root>),
}

/// One window's place. Clones share it.
#[derive(Clone, Default)]
pub(crate) struct WindowSlot(Rc<Cell<State>>);

impl WindowSlot {
    /// Brings the window to the front, or calls `open` if there is none and
    /// none is on its way.
    ///
    /// Takes effect after the current update: the request can come from the
    /// window itself, which cannot be updated while it is dispatching.
    pub(crate) fn show(&self, cx: &mut App, open: impl FnOnce(&mut App) -> Opened + 'static) {
        let slot = self.clone();
        cx.defer(move |cx| {
              match slot.0.get() {
                  State::Opening => return,
                  State::Open(window)
                      if window.update(cx, |_, window, _| window.activate_window())
                               .is_ok() =>
                  {
                      return;
                  }
                  State::Open(_) | State::Closed => {}
              }
              slot.0.set(State::Opening);
              let opened = open(cx);
              cx.spawn(async move |cx| {
                    let result = opened.await;
                    cx.update(|_| slot.resolve(result));
                })
                .detach();
          });
    }

    /// Brings the window to the front if it is open. Like [`Self::show`], takes
    /// effect after the current update.
    pub(crate) fn focus(&self, cx: &mut App) {
        let slot = self.clone();
        cx.defer(move |cx| {
              if let State::Open(window) = slot.0.get() {
                  let _ = window.update(cx, |_, window, _| window.activate_window());
              }
          });
    }

    fn resolve(&self, result: anyhow::Result<WindowHandle<Root>>) {
        match result {
            Ok(window) => self.0.set(State::Open(window)),
            Err(e) => {
                error!("failed to open window: {e:#}");
                self.0.set(State::Closed);
            }
        }
    }
}

/// Types the handle `gpui_kit::open_window` returns, and hands the view to
/// `then` once the window is up.
pub(crate) fn rooted<V: Render>(opened: Task<anyhow::Result<(AnyWindowHandle, Entity<V>)>>,
                                cx: &mut App,
                                then: impl FnOnce(WindowHandle<Root>, Entity<V>, &mut App) + 'static)
                                -> Opened {
    cx.spawn(async move |cx| {
          let (window, view) = opened.await?;
          let window = window.downcast::<Root>()
                             .ok_or_else(|| anyhow::anyhow!("window root is not a gpui-kit Root"))?;
          cx.update(|cx| then(window, view, cx));
          Ok(window)
      })
}

#[cfg(test)]
mod tests;
