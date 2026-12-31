//! Per-file actions in the inspector: the list of what a file allows, the
//! context menu on file rows and the buttons under the file's details.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use dtrpg_core::data::library::{LibraryItem, LibraryItemFile};
use dtrpg_core::data::storage::StorageConfig;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, Window, div, px};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use rust_i18n::t;

use super::metadata_table::platform_reveal_label;
use crate::controllers::library::LibraryController;
use crate::util::file_presence::resolved_item_dir;
use crate::util::item_opener::ItemOpener;
use crate::util::reveal::reveal_in_file_manager;

/// An action the inspector offers on one file of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileAction {
    Download,
    Open,
    ShowInFileManager,
    RemoveDownload,
}

impl FileAction {
    fn label(self) -> String {
        match self {
            Self::Download => t!("catalog.action_download").to_string(),
            Self::Open => t!("catalog.action_open").to_string(),
            Self::ShowInFileManager => platform_reveal_label().to_string(),
            Self::RemoveDownload => t!("catalog.action_remove_download").to_string(),
        }
    }
}

/// The actions valid for a file: Download while it is absent; Open, Show in
/// file manager and Remove Download once it is on disk.
pub(crate) fn file_actions(downloaded: bool) -> &'static [FileAction] {
    if downloaded {
        &[FileAction::Open,
          FileAction::ShowInFileManager,
          FileAction::RemoveDownload]
    }
    else {
        &[FileAction::Download]
    }
}

/// Everything an action on one file needs.
#[derive(Clone)]
pub(crate) struct FileTarget {
    pub(crate) controller: Entity<LibraryController>,
    pub(crate) entry_id:   Arc<str>,
    pub(crate) title:      String,
    pub(crate) file_ix:    usize,
    pub(crate) file_name:  String,
    pub(crate) entry_dir:  PathBuf,
}

impl FileTarget {
    /// The target for file `file_ix` of `item`, which lives in the entry's
    /// storage directory.
    pub(crate) fn new(controller: &Entity<LibraryController>, item: &LibraryItem,
                      file_ix: usize, file: &LibraryItemFile)
                      -> Self {
        Self { controller: controller.clone(),
               entry_id: Arc::clone(&item.id),
               title: item.title.to_string(),
               file_ix,
               file_name: file.name.to_string(),
               entry_dir: resolved_item_dir(&StorageConfig::load(), item) }
    }

    fn path(&self) -> PathBuf {
        self.entry_dir.join(&self.file_name)
    }

    /// Runs `action`; removal asks first, with the entry action's wording.
    pub(crate) fn run(&self, action: FileAction, window: &mut Window, cx: &mut App) {
        match action {
            FileAction::Download => {
                let (id, ix, title) =
                    (Arc::clone(&self.entry_id), self.file_ix, self.title.clone());
                self.controller.update(cx, |ctrl, cx| {
                                   ctrl.request_item_download(&id, ix as u32, title, cx);
                               });
            }
            FileAction::Open => {
                if let Err(error) = ItemOpener::open(&self.path()) {
                    tracing::warn!("open: {error:?}");
                }
            }
            FileAction::ShowInFileManager => reveal(&self.path()),
            FileAction::RemoveDownload => self.confirm_remove(window, cx),
        }
    }

    fn confirm_remove(&self, window: &mut Window, cx: &mut App) {
        let target = self.clone();
        window.open_alert_dialog(cx, move |alert, _, _| {
                  let target = target.clone();
                  alert.confirm()
                       .title(t!("catalog.remove_download_confirm_title",
                                 title = target.file_name.clone()).to_string())
                       .description(t!("catalog.remove_download_confirm_description").to_string())
                       .on_ok(move |_, _window, cx| {
                           target.controller.update(cx, |ctrl, cx| {
                                                ctrl.remove_file_download(&target.entry_id,
                                                                          target.file_ix,
                                                                          &target.entry_dir,
                                                                          cx)
                                            });
                           true
                       })
              });
    }

    /// Adds this file's actions to a context menu.
    pub(crate) fn menu(&self, downloaded: bool, menu: PopupMenu) -> PopupMenu {
        file_actions(downloaded).iter().fold(menu, |menu, &action| {
                                           let target = self.clone();
                                           menu.item(
                PopupMenuItem::new(action.label()).on_click(move |_, window, cx| {
                    target.run(action, window, cx);
                }),
            )
                                       })
    }

    /// One button per valid action, for the selected file's details.
    pub(crate) fn buttons(&self, downloaded: bool) -> AnyElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .children(file_actions(downloaded).iter().map(|&action| {
                let target = self.clone();
                Button::new(format!("file-action-{}-{:?}", self.file_ix, action))
                    .ghost()
                    .outline()
                    .label(action.label())
                    .on_click(move |_, window, cx| target.run(action, window, cx))
            }))
            .into_any_element()
    }
}

fn reveal(path: &Path) {
    if !path.exists() {
        tracing::warn!(path = %path.display(), "reveal: file not found");
        return;
    }
    if let Err(error) = reveal_in_file_manager(path) {
        tracing::warn!("reveal_in_file_manager failed: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absent_file_offers_only_download() {
        assert_eq!(file_actions(false), &[FileAction::Download]);
    }

    #[test]
    fn a_downloaded_file_offers_open_show_and_remove() {
        assert_eq!(file_actions(true),
                   &[FileAction::Open,
                     FileAction::ShowInFileManager,
                     FileAction::RemoveDownload]);
    }
}
