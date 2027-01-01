//! Removing one downloaded file of an entry that has several.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

#[cfg(unix)]
use dtrpg_core::data::collection::entry::CollectionEntry;
use dtrpg_core::data::enums::ItemStatus;
use dtrpg_core::data::storage::StorageConfig;
#[cfg(unix)]
use dtrpg_core::data::storage::collection_dir;
use dtrpg_core::data::storage::roots::StorageRoot;
use dtrpg_core::util::file_presence::resolved_file_path;
use gpui::TestAppContext;

use super::support::*;
use crate::data::events::FileRemoveFailed;

const ORDER_PRODUCT: u64 = 11;

/// An entry "a" of downloaded files called `names`, a storage root under a
/// temporary folder, and the paths the downloads put the files at.
struct Case {
    fixture: Fixture,
    storage: StorageConfig,
    paths:   Vec<PathBuf>,
    _root:   tempfile::TempDir,
}

fn case(cx: &mut TestAppContext, names: &[&str]) -> Case {
    let mut item = item_with_files("a", ORDER_PRODUCT, names.len() as u32);
    for (file, name) in item.files.iter_mut().zip(names) {
        file.name = Arc::from(*name);
        file.downloaded = true;
    }
    item.recompute_status();
    let root = tempfile::tempdir().unwrap();
    let storage = StorageConfig::for_test(root.path().to_path_buf()).with_create_collections(true);
    let paths: Vec<PathBuf> = item.files
                                  .iter()
                                  .map(|file| resolved_file_path(&storage, &item, file))
                                  .collect();
    std::fs::create_dir_all(paths[0].parent().unwrap()).unwrap();
    for path in &paths {
        std::fs::write(path, b"x").unwrap();
    }
    let fixture = fixture_with(cx,
                               ScriptedTransport::open(),
                               ScriptedLibrary::open(),
                               3,
                               vec![item]);
    fixture.controller.update(cx, |ctrl, _| {
                          ctrl.library.record_file_locations(&storage, "a");
                      });
    Case { fixture,
           storage,
           paths,
           _root: root }
}

fn remove(case: &Case, cx: &mut TestAppContext, index: usize, name: &str) {
    let file_id = format!("a-{index}");
    case.fixture.controller.update(cx, |ctrl, cx| {
                               ctrl.remove_file_download("a", &file_id, name, &case.storage, cx)
                           });
}

fn item(case: &Case, cx: &mut TestAppContext) -> dtrpg_core::data::library::LibraryItem {
    case.fixture
        .controller
        .read_with(cx, |ctrl, _| ctrl.item_by_id("a").unwrap())
}

#[gpui::test]
fn removing_one_of_two_downloaded_files_deletes_only_that_file(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);

    remove(&case, cx, 0, "File 0.pdf");

    assert!(!case.paths[0].exists(),
            "a name with a space is saved under its sanitized name");
    assert!(case.paths[1].exists());
    let item = item(&case, cx);
    assert!(!item.files[0].downloaded);
    assert!(item.files[1].downloaded);
    assert_eq!(item.status, ItemStatus::Cloud);
}

#[gpui::test]
fn a_name_that_climbs_out_of_the_folder_deletes_nothing_outside_it(cx: &mut TestAppContext) {
    let case = case(cx, &["../keep.pdf", "File 1.pdf"]);
    let outside = case.paths[0].parent()
                               .unwrap()
                               .parent()
                               .unwrap()
                               .join("keep.pdf");
    std::fs::write(&outside, b"mine").unwrap();

    remove(&case, cx, 0, "../keep.pdf");

    assert!(outside.exists());
    assert!(!case.paths[0].exists());
}

#[gpui::test]
fn a_file_whose_name_changed_since_the_dialog_opened_is_left_alone(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);

    remove(&case, cx, 0, "Another.pdf");

    assert!(case.paths[0].exists());
    assert!(item(&case, cx).files[0].downloaded);
}

#[cfg(unix)]
#[gpui::test]
fn the_files_collection_link_goes_with_it(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);
    case.fixture.controller.update(cx, |ctrl, _| {
                               ctrl.library.set_collections(vec![CollectionEntry { id: 7,
                                                                                  name: Arc::from("Mine"),
                                                                                  member_ids:
                                                                                      Arc::from([ORDER_PRODUCT]),
                                                                                  created_at: 0, }]);
                           });
    let links = collection_dir(&case.storage.root_path(), "Mine");
    std::fs::create_dir_all(&links).unwrap();
    let link = links.join(case.paths[0].file_name().unwrap());
    std::os::unix::fs::symlink(&case.paths[0], &link).unwrap();

    remove(&case, cx, 0, "File 0.pdf");

    assert!(link.symlink_metadata().is_err());
}

#[gpui::test]
fn removing_the_last_file_forgets_where_the_entry_was_kept(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf"]);
    case.fixture.controller.update(cx, |ctrl, _| {
                               ctrl.library.record_file_locations(&case.storage, "a");
                           });
    assert!(!case.fixture
                 .controller
                 .read_with(cx, |ctrl, _| ctrl.library.file_locations_by_item())
                 .is_empty());

    remove(&case, cx, 0, "File 0.pdf");

    let locations = case.fixture
                        .controller
                        .read_with(cx, |ctrl, _| ctrl.library.file_locations_by_item());
    assert!(locations.get("a").is_none_or(Vec::is_empty));
}

#[gpui::test]
fn a_file_is_removed_from_where_it_was_put_after_the_rules_changed(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);
    // The file was put in an "Archive" location, and a rule since moved
    // placement back to the default one, which holds a file of the same name.
    let archive = tempfile::tempdir().unwrap();
    let storage = StorageConfig::for_test(case.storage.root_path()).with_create_collections(true)
                                                                   .with_extra_roots(vec![
        StorageRoot { id:   5,
                      name: "Archive".to_string(),
                      path: archive.path().to_path_buf(), },
    ]);
    let item = item(&case, cx);
    let archived = StorageConfig::path_for_publisher_in(&storage.root(5).unwrap(),
                                                        &item.publisher).join("File_0.pdf");
    std::fs::create_dir_all(archived.parent().unwrap()).unwrap();
    std::fs::write(&archived, b"x").unwrap();
    case.fixture.controller.update(cx, |ctrl, _| {
                               ctrl.library
                                   .index
                                   .lock()
                                   .unwrap()
                                   .set_file_locations("a",
                                                       &[("File 0.pdf".into(), "Archive".into()),
                                                         ("File 1.pdf".into(), "Default".into())])
                                   .unwrap();
                           });

    case.fixture.controller.update(cx, |ctrl, cx| {
                               ctrl.remove_file_download("a", "a-0", "File 0.pdf", &storage, cx)
                           });

    assert!(!archived.exists());
    assert!(case.paths[0].exists(),
            "the same-named file in the default location stays");
    assert!(case.paths[1].exists());
}

#[gpui::test]
fn a_file_with_no_recorded_location_is_not_deleted_or_marked(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);
    case.fixture
        .controller
        .update(cx, |ctrl, _| ctrl.library.clear_file_locations("a"));

    remove(&case, cx, 0, "File 0.pdf");

    assert!(case.paths[0].exists());
    assert!(item(&case, cx).files[0].downloaded);
}

#[gpui::test]
fn removing_one_file_leaves_its_siblings_records(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf", "File 1.pdf"]);

    remove(&case, cx, 0, "File 0.pdf");

    let library = case.fixture
                      .controller
                      .read_with(cx, |ctrl, _| ctrl.library.file_location("a", "File 1.pdf"));
    assert_eq!(library.as_deref(), Some("Default"));
    let gone = case.fixture
                   .controller
                   .read_with(cx, |ctrl, _| ctrl.library.file_location("a", "File 0.pdf"));
    assert_eq!(gone, None);
}

#[gpui::test]
fn a_missing_storage_root_keeps_the_record_and_says_so(cx: &mut TestAppContext) {
    let case = case(cx, &["File 0.pdf"]);
    let unmounted = StorageConfig::for_test(case.storage.root_path().join("unmounted"));
    let messages = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&messages);
    cx.update(|cx| {
          cx.subscribe(&case.fixture.controller,
                       move |_, event: &FileRemoveFailed, _| {
                           seen.borrow_mut().push(event.message.clone());
                       })
            .detach();
      });

    case.fixture.controller.update(cx, |ctrl, cx| {
                               ctrl.remove_file_download("a", "a-0", "File 0.pdf", &unmounted, cx)
                           });

    assert!(item(&case, cx).files[0].downloaded);
    let location = case.fixture
                       .controller
                       .read_with(cx, |ctrl, _| ctrl.library.file_location("a", "File 0.pdf"));
    assert_eq!(location.as_deref(), Some("Default"));
    assert_eq!(messages.borrow().len(), 1);
}
