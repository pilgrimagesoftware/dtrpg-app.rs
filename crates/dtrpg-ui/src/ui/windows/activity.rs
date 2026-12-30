//! Root view for the activity window: the status bar's activity list in a
//! window of its own.

use dtrpg_core::data::activity::ActivitySnapshot;
use gpui::{Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::controllers::activity::ActivityController;
use crate::data::events::ActivityChanged;
use crate::data::theme::LibriTheme;
use crate::ui::views::activity_panel::{ActivityPlacement, render_activity_panel};

/// Root view for the activity window.
pub struct ActivityWindowView {
    activity: Entity<ActivityController>,
    /// Taken when the controller changes, so frames do not rebuild it.
    snapshot: ActivitySnapshot,
}

impl ActivityWindowView {
    /// Shows `activity`, kept up to date as operations progress.
    pub fn new(activity: Entity<ActivityController>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(&activity, |this, activity, _: &ActivityChanged, cx| {
              this.snapshot = activity.read(cx).snapshot();
              cx.notify();
          })
          .detach();
        let snapshot = activity.read(cx).snapshot();
        Self { activity, snapshot }
    }

    /// The activity state the window is showing.
    #[must_use]
    pub const fn snapshot(&self) -> &ActivitySnapshot {
        &self.snapshot
    }
}

impl Render for ActivityWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<LibriTheme>().clone();
        let colors = &theme.colors;
        window.set_rem_size(theme.fonts.ui_text_size);

        div().size_full()
             .bg(colors.surface)
             .text_color(colors.text_primary)
             .child(render_activity_panel(&self.snapshot,
                                          self.activity.clone(),
                                          colors,
                                          ActivityPlacement::Window))
    }
}
