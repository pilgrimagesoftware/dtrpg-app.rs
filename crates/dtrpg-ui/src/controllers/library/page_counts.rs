//! Counting the pages of the downloaded files, for the footer's total and the
//! Pages column.

use super::*;

impl LibraryController {
    /// Counts the pages of `downloaded`, the item just downloaded, or if `None`
    /// (at load, and after a disk check changes anything) of every item still
    /// uncounted, so unreadable PDFs are retried then. Runs on a background
    /// thread, as reading a PDF would stall a frame, then redraws if the
    /// total may have changed.
    pub(super) fn count_pages(&self, downloaded: Option<Arc<str>>, cx: &mut Context<Self>) {
        let library = Arc::clone(&self.library);
        cx.spawn(async move |this, cx| {
              let recorded = cx.background_executor()
                               .spawn(async move {
                                   let storage = StorageConfig::load();
                                   match downloaded {
                                       Some(id) => {
                                           library.record_page_counts(&storage, &id);
                                           true
                                       }
                                       None => library.record_missing_page_counts(&storage),
                                   }
                               })
                               .await;
              if recorded {
                  this.update(cx, |ctrl, cx| {
                          ctrl.refresh_section_counts();
                          ctrl.invalidate_cache();
                          cx.emit(LibraryChanged);
                      })
                      .ok();
              }
          })
          .detach();
    }
}
