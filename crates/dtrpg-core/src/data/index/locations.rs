//! SQLite operations for where each downloaded file is kept.
//!
//! A file's location is the name of the storage location it was put in, written
//! when it was downloaded, so it stays true when the placement rules change
//! later.

use std::collections::HashMap;

use rusqlite::{Connection, params};

use super::{IndexError, LibraryIndex};
use crate::catalog_scan;

/// Replaces what is recorded for `item_id` with `locations`, pairs of a file's
/// name and the name of the location it is in.
fn set(conn: &mut Connection, item_id: &str, locations: &[(String, String)])
       -> rusqlite::Result<()> {
    let transaction = conn.transaction()?;
    transaction.execute("DELETE FROM file_locations WHERE item_id = ?1",
                        params![item_id])?;
    for (file_name, location) in locations {
        transaction.execute(
                            "INSERT INTO file_locations (item_id, file_name, location)
             VALUES (?1, ?2, ?3)",
                            params![item_id, file_name, location],
        )?;
    }
    transaction.commit()
}

/// Forgets where `item_id`'s files were.
fn clear(conn: &Connection, item_id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM file_locations WHERE item_id = ?1",
                 params![item_id])?;
    Ok(())
}

/// The names of the locations each item has files in, by item id, without
/// repeats and in name order. Items with no recorded file are left out.
#[track_caller]
fn by_item(conn: &Connection) -> rusqlite::Result<HashMap<String, Vec<String>>> {
    catalog_scan!();
    let mut statement = conn.prepare(
                                     "SELECT DISTINCT item_id, location FROM file_locations
         ORDER BY item_id, location",
    )?;
    let rows = statement.query_map([], |row| {
                            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                        })?;
    let mut by_item: HashMap<String, Vec<String>> = HashMap::new();
    for row in rows {
        let (item_id, location) = row?;
        by_item.entry(item_id).or_default().push(location);
    }
    Ok(by_item)
}

/// The names of the locations `item_id` has files in, in name order.
fn of_item(conn: &Connection, item_id: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare(
                                     "SELECT DISTINCT location FROM file_locations
         WHERE item_id = ?1 ORDER BY location",
    )?;
    statement.query_map(params![item_id], |row| row.get(0))?
             .collect()
}

/// The ids of downloaded items that have no recorded file location: those
/// downloaded before locations were recorded.
#[track_caller]
fn downloaded_without_location(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    catalog_scan!();
    let mut statement = conn.prepare(
                                     "SELECT id FROM items
         WHERE status = 'downloaded'
         AND id NOT IN (SELECT item_id FROM file_locations)",
    )?;
    statement.query_map([], |row| row.get(0))?.collect()
}

impl LibraryIndex {
    /// Replaces what is recorded about where `item_id`'s files are kept with
    /// `locations`, pairs of a file's name and its storage location's name.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the write fails.
    pub fn set_file_locations(&mut self, item_id: &str, locations: &[(String, String)])
                              -> Result<(), IndexError> {
        Ok(set(&mut self.conn, item_id, locations)?)
    }

    /// Records where one file of `item_id` is kept, leaving the rest of the
    /// entry's records as they are.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the write fails.
    pub fn set_file_location(&mut self, item_id: &str, file_name: &str, location: &str)
                             -> Result<(), IndexError> {
        let transaction = self.conn.transaction()?;
        transaction.execute("DELETE FROM file_locations WHERE item_id = ?1 AND file_name = ?2",
                            params![item_id, file_name])?;
        transaction.execute(
                            "INSERT INTO file_locations (item_id, file_name, location)
             VALUES (?1, ?2, ?3)",
                            params![item_id, file_name, location],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Forgets where `item_id`'s files are kept, and their page counts, for
    /// when they are removed.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the write fails.
    pub fn clear_file_locations(&self, item_id: &str) -> Result<(), IndexError> {
        super::pages::clear(&self.conn, item_id)?;
        Ok(clear(&self.conn, item_id)?)
    }

    /// The name of the storage location `file_name` of `item_id` was put in,
    /// if it is recorded.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the query fails.
    pub fn file_location_of(&self, item_id: &str, file_name: &str)
                            -> Result<Option<String>, IndexError> {
        use rusqlite::OptionalExtension;
        Ok(self.conn
               .query_row("SELECT location FROM file_locations
                           WHERE item_id = ?1 AND file_name = ?2",
                          params![item_id, file_name],
                          |row| row.get(0))
               .optional()?)
    }

    /// Forgets the location and page count of one file of `item_id`, leaving
    /// the rest of the entry's records as they are.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the write fails.
    pub fn forget_file(&self, item_id: &str, file_name: &str) -> Result<(), IndexError> {
        super::pages::clear_file(&self.conn, item_id, file_name)?;
        self.conn
            .execute("DELETE FROM file_locations WHERE item_id = ?1 AND file_name = ?2",
                     params![item_id, file_name])?;
        Ok(())
    }

    /// The names of the storage locations each item has files in, by item id.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the query fails.
    #[track_caller]
    pub fn file_locations_by_item(&self) -> Result<HashMap<String, Vec<String>>, IndexError> {
        Ok(by_item(&self.conn)?)
    }

    /// The names of the storage locations `item_id` has files in.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the query fails.
    pub fn file_locations_of(&self, item_id: &str) -> Result<Vec<String>, IndexError> {
        Ok(of_item(&self.conn, item_id)?)
    }

    /// The ids of downloaded items with no recorded file location.
    ///
    /// # Errors
    ///
    /// Returns [`IndexError::Sqlite`] if the query fails.
    #[track_caller]
    pub fn downloaded_items_without_location(&self) -> Result<Vec<String>, IndexError> {
        Ok(downloaded_without_location(&self.conn)?)
    }
}
