//! Where a secondary window lives. Windows open asynchronously, so a window
//! that has been asked for but is not up yet has to count too, or a second
//! request opens a duplicate.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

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
    /// Holds the request's number, so a closed or replaced request is told
    /// apart from the current one when it resolves.
    Opening(u64),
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
                  State::Opening(_) => return,
                  State::Open(window)
                      if window.update(cx, |_, window, _| window.activate_window())
                               .is_ok() =>
                  {
                      return;
                  }
                  State::Open(_) | State::Closed => {}
              }
              static REQUESTS: AtomicU64 = AtomicU64::new(0);
              let request = REQUESTS.fetch_add(1, Ordering::Relaxed);
              slot.0.set(State::Opening(request));
              let opened = open(cx);
              cx.spawn(async move |cx| {
                    let result = opened.await;
                    cx.update(|cx| slot.resolve(request, result, cx));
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

    /// Closes the window, or abandons the request for one. Returns whether
    /// there was either.
    pub(crate) fn close(&self, cx: &mut App) -> bool {
        match self.0.take() {
            State::Closed => false,
            State::Opening(_) => true,
            State::Open(window) => window.update(cx, |_, window, _| window.remove_window())
                                         .is_ok(),
        }
    }

    fn resolve(&self, request: u64, result: anyhow::Result<WindowHandle<Root>>, cx: &mut App) {
        let current = matches!(self.0.get(), State::Opening(pending) if pending == request);
        match result {
            Ok(window) if current => self.0.set(State::Open(window)),
            Ok(window) => {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
            Err(e) => {
                error!("failed to open window: {e:#}");
                if current {
                    self.0.set(State::Closed);
                }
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
