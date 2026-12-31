//! Removing one downloaded file of an entry that has several.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dtrpg_core::data::enums::ItemStatus;
use gpui::TestAppContext;

use super::support::*;

#[gpui::test]
fn removing_one_of_two_downloaded_files_deletes_only_that_file(cx: &mut TestAppContext) {
    let mut item = item_with_files("a", 11, 2);
    for file in &mut item.files {
        file.downloaded = true;
    }
    item.recompute_status();
    let fixture = fixture_with(cx,
                               ScriptedTransport::open(),
                               ScriptedLibrary::open(),
                               3,
                               vec![item]);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("File 0.pdf"), b"0").unwrap();
    std::fs::write(dir.path().join("File 1.pdf"), b"1").unwrap();

    fixture.controller.update(cx, |ctrl, cx| {
                          ctrl.remove_file_download("a", 0, dir.path(), cx)
                      });

    assert!(!dir.path().join("File 0.pdf").exists());
    assert!(dir.path().join("File 1.pdf").exists());
    let item = fixture.controller
                      .read_with(cx, |ctrl, _| ctrl.item_by_id("a").unwrap());
    assert!(!item.files[0].downloaded);
    assert!(item.files[1].downloaded);
    assert_eq!(item.status, ItemStatus::Cloud);
}
