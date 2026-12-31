use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use dtrpg_core::data::auth_state::AuthState;
use dtrpg_core::platform::PlatformKind;
use gpui::{App, AppContext as _, Entity, MenuItem, TestAppContext};
use gpui_kit::component::input::{InputEvent, InputState};

use super::{LibraryWindowHandle, create_window, on_failure, show_library_window};
use crate::controllers::auth_state::AuthStateController;
use crate::controllers::library::tests::support::{ScriptedTransport, fixture};
use crate::controllers::settings::SettingsController;
use crate::controllers::settings::tests::UnusedLoginService;
use crate::data::theme::LibriTheme;
use crate::ui::actions::ShowLibrary;
use crate::ui::app::{ViewMenuState, build_menus_for};
use crate::ui::views::root::{LibraryRootView, Session};

/// Text typed into the file opener and Anthropic key fields.
const TYPED: [&str; 2] = ["epub", "not-a-real-key"];

const TYPED_THEME: &str = "unsaved = true";

/// The file opener, Anthropic key and rule value fields.
fn text_inputs(settings: &Entity<SettingsController>, cx: &App) -> Vec<Entity<InputState>> {
    let ctrl = settings.read(cx);
    [ctrl.file_opener_input(),
     ctrl.anthropic_key_input(),
     ctrl.rule_editor().input.clone()].into_iter()
                                      .flatten()
                                      .collect()
}

/// The open windows, and the settings controller's file opener input.
fn settings_state(settings: &Entity<SettingsController>, cx: &mut TestAppContext)
                  -> (Vec<gpui::WindowId>, Option<gpui::EntityId>) {
    cx.update(|cx| {
          let windows = cx.windows().iter().map(|w| w.window_id()).collect();
          let input = settings.read(cx).file_opener_input().map(|i| i.entity_id());
          (windows, input)
      })
}

#[gpui::test]
fn reopening_the_library_keeps_settings_open_and_wired(cx: &mut TestAppContext) {
    let library = fixture(cx, ScriptedTransport::open(), 1, &[]);
    cx.update(|cx| {
          gpui_kit::component::init(cx);
          cx.set_global(LibriTheme::default_theme());
      });
    let settings = cx.new(|_| SettingsController::for_test(Arc::new(UnusedLoginService)));
    let auth = cx.new(|_| AuthStateController::new(AuthState::Unauthenticated));
    let session = Session::for_test(library.controller.clone(),
                                    settings.clone(),
                                    library.activity.clone(),
                                    auth);
    cx.update(|cx| {
          create_window(cx, move |window, cx| {
              LibraryRootView::attach(window, cx, session, None)
          }).detach();
      });
    cx.run_until_parked();
    cx.update(|cx| {
          let view = cx.global::<LibraryWindowHandle>().view.clone();
          view.update(cx, |view, cx| view.show_settings(cx));
      });
    cx.run_until_parked();
    let (before, old_input) = settings_state(&settings, cx);
    let library_window = cx.update(|cx| cx.global::<LibraryWindowHandle>().window);
    settings.update(cx, |ctrl, cx| {
                ctrl.open_rule_editor(None, &HashMap::new(), cx);
                ctrl.set_rule_value("Chaosium".to_owned(), cx);
            });
    let typed = library_window.update(cx, |_, window, cx| {
                                  for (input, text) in text_inputs(&settings, cx).iter().zip(TYPED)
                                  {
                                      input.update(cx, |state, cx| {
                                               state.set_value(text, window, cx);
                                           });
                                  }
                                  let editor = settings.read(cx).theme_editor_input();
                                  if let Some(editor) = editor {
                                      editor.update(cx, |state, cx| {
                                                state.set_value(TYPED_THEME, window, cx);
                                            });
                                  }
                              });
    assert!(typed.is_ok());
    let closed = library_window.update(cx, |_, window, _| window.remove_window());
    assert!(closed.is_ok());

    cx.update(show_library_window);
    cx.run_until_parked();

    let (after, new_input) = settings_state(&settings, cx);
    // The settings window is the one from before, so its place and size are
    // too.
    let settings_windows = before.iter()
                                 .filter(|id| **id != library_window.window_id())
                                 .collect::<Vec<_>>();
    assert_eq!(settings_windows.len(), 1);
    assert!(after.contains(settings_windows[0]));
    assert_eq!(after.len(), 2);
    // The file opener field is a new one that reports to the new view.
    assert_ne!(old_input, new_input);
    cx.update(|cx| {
          let inputs = text_inputs(&settings, cx);
          let values = inputs.iter()
                             .map(|input| input.read(cx).value().to_string())
                             .collect::<Vec<_>>();
          assert_eq!(values, [TYPED[0], TYPED[1], "Chaosium"]);
          let theme = settings.read(cx)
                              .theme_editor_input()
                              .map(|editor| editor.read(cx).value().to_string());
          assert_eq!(theme.as_deref(), Some(TYPED_THEME));
          let view = cx.global::<LibraryWindowHandle>().view.clone();
          view.update(cx, |view, cx| view.show_settings(cx));
      });
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 2);

    // Leaving the new field empty cancels the pending row.
    let input = cx.update(|cx| settings.read(cx).file_opener_input());
    settings.update(cx, |ctrl, cx| ctrl.begin_file_opener_for_test(cx));
    cx.update(|cx| {
          if let Some(input) = input {
              input.update(cx, |_, cx| cx.emit(InputEvent::Blur));
          }
      });
    cx.run_until_parked();
    let pending = settings.read_with(cx, |ctrl, _| ctrl.snapshot().pending_file_opener);
    assert!(pending.is_none());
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
