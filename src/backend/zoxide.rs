//! zoxide backend (https://github.com/ajeetdsouza/zoxide)
//!
//! Reads the zoxide database from ~/.local/share/zoxide/db.zo
//! Format: Custom binary/text format (v2 uses simple text)

use crate::backend::JumpBackend;
use crate::entry::Entry;
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Backend for zoxide
pub struct ZoxideBackend;

impl JumpBackend for ZoxideBackend {
    fn load() -> Result<Vec<Entry>> {
        match Self::default_path() {
            Some(path) => Self::load_from(path),
            None => Err(Error::NoDatabaseFound),
        }
    }

    fn load_from(path: PathBuf) -> Result<Vec<Entry>> {
        if !path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&path)?;
        let mut entries = Vec::new();

        for line in content.lines() {
            if let Some(entry) = Self::parse_line(line) {
                // Only include directories that still exist
                if entry.path.is_dir() {
                    entries.push(entry);
                }
            }
        }

        Ok(entries)
    }

    fn save(entries: &[Entry]) -> Result<()> {
        match Self::default_path() {
            Some(path) => Self::save_to(&path, entries),
            None => Err(Error::NoDatabaseFound),
        }
    }

    fn save_to(path: &Path, entries: &[Entry]) -> Result<()> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content: String = entries
            .iter()
            .map(Self::serialize_entry)
            .collect::<Vec<_>>()
            .join("\n");

        fs::write(path, content)?;
        Ok(())
    }

    fn default_path() -> Option<PathBuf> {
        dirs::data_local_dir().map(|d| d.join("zoxide").join("db.zo"))
    }

    fn serialize_entry(entry: &Entry) -> String {
        format!(
            "{}|{}|{}",
            entry.path.display(),
            entry.rank,
            entry.timestamp
        )
    }
}

impl ZoxideBackend {
    /// Parse a single line from the zoxide database
    /// Format (v2): path|rank|timestamp (similar to z)
    fn parse_line(line: &str) -> Option<Entry> {
        // zoxide v2 uses pipe-separated format like z
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 2 {
            let path = PathBuf::from(parts[0]);
            let rank = parts[1].parse::<f64>().ok()?;
            // Timestamp is optional in some versions
            let timestamp = parts
                .get(2)
                .and_then(|t| t.parse::<u64>().ok())
                .unwrap_or(0);
            Some(Entry::new(path, rank, timestamp))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        let entry = ZoxideBackend::parse_line("/home/user/projects|42|1700000000").unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/projects"));
        assert_eq!(entry.rank, 42.0);
        assert_eq!(entry.timestamp, 1700000000);
    }

    #[test]
    fn test_parse_line_no_timestamp() {
        let entry = ZoxideBackend::parse_line("/home/user/projects|42").unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/projects"));
        assert_eq!(entry.rank, 42.0);
        assert_eq!(entry.timestamp, 0);
    }
}
