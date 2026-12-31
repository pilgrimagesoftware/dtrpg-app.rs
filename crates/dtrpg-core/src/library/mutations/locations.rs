//! `Library` methods that record which storage location each downloaded file
//! was put in.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, PoisonError};

use crate::data::storage::StorageConfig;
use crate::library::Library;
use crate::util::file_presence::collection_ids_for_item;

impl Library {
    /// Records that file number `index` of `item_id` is in the location of
    /// `storage` that `dest`, the path it was downloaded to, lies in.
    ///
    /// The destination is chosen when the download starts, so the rules may no
    /// longer lead there. The entry's other records are left as they are. A
    /// failure to write, or a location removed meanwhile, is logged, not
    /// returned.
    pub fn record_file_location(&self, storage: &StorageConfig, item_id: &str, index: u32,
                                dest: &Path) {
        let Some(item) = self.item_by_id(item_id)
        else {
            return;
        };
        let Some(file) = item.files.get(index as usize)
        else {
            return;
        };
        // `dest` is `{root}/items/{publisher}/{file}`.
        let saved_root = dest.ancestors().nth(3);
        let Some(root) = storage.roots()
                                .into_iter()
                                .find(|root| Some(root.path.as_path()) == saved_root)
        else {
            tracing::warn!("no storage location holds the downloaded file; not recorded");
            return;
        };
        let written = self.index
                          .lock()
                          .unwrap_or_else(PoisonError::into_inner)
                          .set_file_location(item_id, &file.name, &root.name);
        if let Err(error) = written {
            tracing::error!(%error, "failed to record a file location in the library index");
        }
    }

    /// Records the storage location of each downloaded file of `item_id`, as
    /// the placement rules in `storage` choose it now, replacing what was
    /// recorded.
    ///
    /// For entries with no record at all (see
    /// [`Self::record_missing_file_locations`]). A failure to write is logged,
    /// not returned: a later run tries again.
    pub fn record_file_locations(&self, storage: &StorageConfig, item_id: &str) {
        let Some(item) = self.item_by_id(item_id)
        else {
            return;
        };
        let collection_ids = collection_ids_for_item(&item, &self.collections());
        let locations: Vec<(String, String)> = item.files
                                                   .iter()
                                                   .filter(|file| file.downloaded)
                                                   .map(|file| {
                                                       let root =
                        storage.resolve_root_for(&item.publisher, &collection_ids, file.size_mb);
                                                       (file.name.to_string(), root.name)
                                                   })
                                                   .collect();
        let written = self.index
                          .lock()
                          .unwrap_or_else(PoisonError::into_inner)
                          .set_file_locations(item_id, &locations);
        if let Err(error) = written {
            tracing::error!(%error, "failed to record file locations in the library index");
        }
    }

    /// Forgets where `item_id`'s files were, for when its downloads are
    /// removed.
    pub fn clear_file_locations(&self, item_id: &str) {
        let cleared = self.index
                          .lock()
                          .unwrap_or_else(PoisonError::into_inner)
                          .clear_file_locations(item_id);
        if let Err(error) = cleared {
            tracing::error!(%error, "failed to clear file locations in the library index");
        }
    }

    /// The name of the storage location `file_name` of `item_id` was put in,
    /// as recorded when it was downloaded.
    #[must_use]
    pub fn file_location(&self, item_id: &str, file_name: &str) -> Option<String> {
        self.index
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .file_location_of(item_id, file_name)
            .map_err(|error| tracing::warn!(%error, "library index query failed"))
            .ok()
            .flatten()
    }

    /// Forgets the location and page count of one file, for when it is
    /// removed.
    pub fn forget_file(&self, item_id: &str, file_name: &str) {
        let forgotten = self.index
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .forget_file(item_id, file_name);
        if let Err(error) = forgotten {
            tracing::error!(%error, "failed to forget a file in the library index");
        }
    }

    /// Records locations for downloaded items that have none, which are those
    /// downloaded before locations were recorded. Their location is taken from
    /// the placement rules in `storage`, the best that is known.
    #[track_caller]
    pub fn record_missing_file_locations(&self, storage: &StorageConfig) {
        let missing = self.index
                          .lock()
                          .unwrap_or_else(PoisonError::into_inner)
                          .downloaded_items_without_location()
                          .map_err(|error| tracing::warn!(%error, "library index query failed"))
                          .unwrap_or_default();
        for item_id in missing {
            self.record_file_locations(storage, &item_id);
        }
    }

    /// The pages in each downloaded item's files, by item id.
    #[must_use]
    #[track_caller]
    pub fn file_pages_by_item(&self) -> HashMap<String, u32> {
        self.index
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .file_pages_by_item()
            .map_err(|error| tracing::warn!(%error, "library index query failed"))
            .unwrap_or_default()
    }

    /// The names of the storage locations each downloaded item has files in, by
    /// item id.
    #[must_use]
    #[track_caller]
    pub fn file_locations_by_item(&self) -> HashMap<Arc<str>, Vec<String>> {
        let by_item = self.index
                          .lock()
                          .unwrap_or_else(PoisonError::into_inner)
                          .file_locations_by_item()
                          .map_err(|error| tracing::warn!(%error, "library index query failed"))
                          .unwrap_or_default();
        by_item.into_iter()
               .map(|(item_id, locations)| (Arc::from(item_id), locations))
               .collect()
    }
}

#[cfg(test)]
mod tests;
