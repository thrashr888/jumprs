//! # jumprs
//!
//! Unified API for reading and writing directory jumper databases.
//!
//! Supports multiple directory jumper tools:
//! - [zoxide](https://github.com/ajeetdsouza/zoxide)
//! - [z](https://github.com/rupa/z)
//! - [autojump](https://github.com/wting/autojump)
//! - [fasd](https://github.com/clvv/fasd)
//!
//! ## Quick Start
//!
//! ```no_run
//! use jumprs::Database;
//!
//! // Auto-detect the first available database
//! let db = Database::detect().expect("no jump database found");
//!
//! // Search for directories matching a query
//! let results = db.search("proj");
//! for entry in results.iter().take(5) {
//!     println!("{}: {:.0}", entry.path.display(), entry.frecency());
//! }
//!
//! // Get the best match
//! if let Some(best) = db.best_match("proj") {
//!     println!("Best match: {}", best.path.display());
//! }
//! ```
//!
//! ## Recording Visits
//!
//! ```no_run
//! use jumprs::{Database, Backend};
//! use std::path::PathBuf;
//!
//! // Load or create a database
//! let mut db = Database::with_backend(Backend::Z).unwrap();
//!
//! // Record a directory visit (updates rank and timestamp)
//! db.add_visit(PathBuf::from("/home/user/projects"));
//!
//! // Save changes to disk
//! db.save().expect("failed to save database");
//! ```
//!
//! ## Specifying a Backend
//!
//! ```no_run
//! use jumprs::{Database, Backend};
//!
//! // Use a specific backend
//! let db = Database::with_backend(Backend::Z).expect("z database not found");
//!
//! // Get top directories by frecency
//! for entry in db.top_dirs(10) {
//!     println!("{}", entry.path.display());
//! }
//! ```

mod backend;
mod entry;
mod error;

pub use backend::Backend;
pub use entry::Entry;
pub use error::{Error, Result};

use backend::{AutojumpBackend, FasdBackend, JumpBackend, ZBackend, ZoxideBackend};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// A directory jump database
#[derive(Debug)]
pub struct Database {
    entries: Vec<Entry>,
    backend: Backend,
    /// Track if changes have been made since last save
    dirty: bool,
}

impl Database {
    /// Auto-detect and load the first available database
    ///
    /// Checks in priority order: zoxide → z → autojump → fasd
    ///
    /// Returns an error if no database is found.
    pub fn detect() -> Result<Self> {
        Self::with_backend(Backend::Auto)
    }

    /// Load a database using a specific backend
    pub fn with_backend(backend: Backend) -> Result<Self> {
        let (entries, actual_backend) = match backend {
            Backend::Auto => {
                if let Some(detected) = Backend::detect() {
                    let entries = Self::load_backend(detected)?;
                    (entries, detected)
                } else {
                    return Err(Error::NoDatabaseFound);
                }
            }
            specific => {
                let entries = Self::load_backend(specific)?;
                (entries, specific)
            }
        };

        Ok(Self {
            entries,
            backend: actual_backend,
            dirty: false,
        })
    }

    /// Create an empty database with the specified backend
    ///
    /// Useful for creating a new database from scratch.
    pub fn new(backend: Backend) -> Self {
        let actual_backend = if backend == Backend::Auto {
            Backend::Z // Default to z format for new databases
        } else {
            backend
        };

        Self {
            entries: Vec::new(),
            backend: actual_backend,
            dirty: false,
        }
    }

    /// Load entries from a specific backend
    fn load_backend(backend: Backend) -> Result<Vec<Entry>> {
        match backend {
            Backend::Auto => Err(Error::UnsupportedBackend("Auto".to_string())),
            Backend::Zoxide => ZoxideBackend::load(),
            Backend::Z => ZBackend::load(),
            Backend::Autojump => AutojumpBackend::load(),
            Backend::Fasd => FasdBackend::load(),
        }
    }

    /// Get the backend type used by this database
    pub fn backend(&self) -> Backend {
        self.backend
    }

    /// Check if the database is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get the number of entries in the database
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Search for directories matching a query
    ///
    /// Query terms are space-separated and matched as substrings.
    /// Returns results sorted by frecency (highest first).
    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let query_lower = query.to_lowercase();
        let terms: Vec<&str> = query_lower.split_whitespace().collect();

        if terms.is_empty() {
            return self.top_dirs(self.entries.len());
        }

        let mut results: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| {
                let path_lower = entry.path.to_string_lossy().to_lowercase();
                terms.iter().all(|term| path_lower.contains(term))
            })
            .collect();

        results.sort_by(|a, b| {
            b.frecency()
                .partial_cmp(&a.frecency())
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        results
    }

    /// Get the best match for a query (highest frecency)
    pub fn best_match(&self, query: &str) -> Option<&Entry> {
        self.search(query).into_iter().next()
    }

    /// Get top N matches for a query
    pub fn top_matches(&self, query: &str, n: usize) -> Vec<&Entry> {
        self.search(query).into_iter().take(n).collect()
    }

    /// Get top N directories by frecency
    pub fn top_dirs(&self, n: usize) -> Vec<&Entry> {
        let mut entries: Vec<&Entry> = self.entries.iter().collect();
        entries.sort_by(|a, b| {
            b.frecency()
                .partial_cmp(&a.frecency())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        entries.into_iter().take(n).collect()
    }

    /// Get all entries
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Iterate over all entries
    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    // === Write Methods ===

    /// Record a visit to a directory
    ///
    /// If the directory already exists in the database, increments its rank
    /// and updates the timestamp. Otherwise, adds a new entry with rank 1.
    pub fn add_visit(&mut self, path: PathBuf) {
        let now = Self::now();

        // Look for existing entry
        if let Some(entry) = self.entries.iter_mut().find(|e| e.path == path) {
            entry.rank += 1.0;
            entry.timestamp = now;
        } else {
            // Add new entry
            self.entries.push(Entry::new(path, 1.0, now));
        }

        self.dirty = true;
    }

    /// Remove a directory from the database
    ///
    /// Returns true if the entry was found and removed.
    pub fn remove(&mut self, path: &PathBuf) -> bool {
        let len_before = self.entries.len();
        self.entries.retain(|e| &e.path != path);
        let removed = self.entries.len() < len_before;
        if removed {
            self.dirty = true;
        }
        removed
    }

    /// Remove directories that no longer exist on the filesystem
    ///
    /// Returns the number of entries removed.
    pub fn clean(&mut self) -> usize {
        let len_before = self.entries.len();
        self.entries.retain(|e| e.path.is_dir());
        let removed = len_before - self.entries.len();
        if removed > 0 {
            self.dirty = true;
        }
        removed
    }

    /// Check if there are unsaved changes
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Save the database to disk
    ///
    /// Writes changes to the backend's default location.
    pub fn save(&mut self) -> Result<()> {
        self.save_backend()?;
        self.dirty = false;
        Ok(())
    }

    /// Save entries using the appropriate backend
    fn save_backend(&self) -> Result<()> {
        match self.backend {
            Backend::Auto => Err(Error::UnsupportedBackend("Auto".to_string())),
            Backend::Zoxide => ZoxideBackend::save(&self.entries),
            Backend::Z => ZBackend::save(&self.entries),
            Backend::Autojump => AutojumpBackend::save(&self.entries),
            Backend::Fasd => FasdBackend::save(&self.entries),
        }
    }

    /// Get current Unix timestamp
    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

impl IntoIterator for Database {
    type Item = Entry;
    type IntoIter = std::vec::IntoIter<Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a> IntoIterator for &'a Database {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_detect() {
        // May or may not find a database depending on the system
        let _ = Backend::detect();
    }

    #[test]
    fn test_empty_search() {
        // Create a database with test entries would require mocking
        // For now just test that search doesn't panic
        if let Ok(db) = Database::detect() {
            let _ = db.search("");
            let _ = db.search("nonexistent");
        }
    }
}
