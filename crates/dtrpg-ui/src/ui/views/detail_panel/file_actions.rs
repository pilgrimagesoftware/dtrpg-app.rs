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

/// Everything an action on one file needs. Where the file is on disk is not
/// held here: it is worked out when an action runs, from the storage settings
/// and collections as they are then.
#[derive(Clone)]
pub(crate) struct FileTarget {
    pub(crate) controller: Entity<LibraryController>,
    pub(crate) entry_id:   Arc<str>,
    pub(crate) title:      String,
    pub(crate) file_ix:    usize,
    pub(crate) file_id:    String,
    pub(crate) file_name:  String,
}

impl FileTarget {
    /// The target for file `file_ix` of `item`.
    pub(crate) fn new(controller: &Entity<LibraryController>, item: &LibraryItem,
                      file_ix: usize, file: &LibraryItemFile)
                      -> Self {
        Self { controller: controller.clone(),
               entry_id: Arc::clone(&item.id),
               title: item.title.to_string(),
               file_ix,
               file_id: file.id.to_string(),
               file_name: file.name.to_string() }
    }

    /// Where the file is on disk now, as the download put it.
    fn path(&self, cx: &App) -> Option<PathBuf> {
        self.controller
            .read(cx)
            .locate_file(&self.entry_id,
                         &self.file_id,
                         &self.file_name,
                         &StorageConfig::load())
            .map(|(_, path, _)| path)
    }

    /// Runs `action`; removal asks first.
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
                if let Some(path) = self.path(cx)
                   && let Err(error) = ItemOpener::open(&path)
                {
                    tracing::warn!("open: {error:?}");
                }
            }
            FileAction::ShowInFileManager => {
                if let Some(path) = self.path(cx) {
                    reveal(&path);
                }
            }
            FileAction::RemoveDownload => self.confirm_remove(window, cx),
        }
    }

    /// Asks before deleting the file, saying that it is deleted from disk.
    fn confirm_remove(&self, window: &mut Window, cx: &mut App) {
        let target = self.clone();
        window.open_alert_dialog(cx, move |alert, _, _| {
                  let target = target.clone();
                  alert.confirm()
                       .title(t!("detail.file_remove_confirm_title",
                                 name = target.file_name.clone()).to_string())
                       .description(t!("detail.file_remove_confirm_description").to_string())
                       .on_ok(move |_, _window, cx| {
                           target.controller.update(cx, |ctrl, cx| {
                                                ctrl.remove_file_download(&target.entry_id,
                                                                          &target.file_id,
                                                                          &target.file_name,
                                                                          &StorageConfig::load(),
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
