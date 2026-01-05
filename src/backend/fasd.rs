//! fasd backend (https://github.com/clvv/fasd)
//!
//! Reads the fasd database from ~/.fasd
//! Format: path|rank|timestamp (same as z)

use crate::backend::JumpBackend;
use crate::entry::Entry;
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Backend for fasd
pub struct FasdBackend;

impl JumpBackend for FasdBackend {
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
        let content: String = entries
            .iter()
            .map(Self::serialize_entry)
            .collect::<Vec<_>>()
            .join("\n");

        fs::write(path, content)?;
        Ok(())
    }

    fn default_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".fasd"))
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

impl FasdBackend {
    /// Parse a single line from the fasd database
    /// Format: path|rank|timestamp (same as z)
    fn parse_line(line: &str) -> Option<Entry> {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 3 {
            let path = PathBuf::from(parts[0]);
            let rank = parts[1].parse::<f64>().ok()?;
            let timestamp = parts[2].parse::<u64>().ok()?;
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
        let entry = FasdBackend::parse_line("/home/user/projects|42|1700000000").unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/projects"));
        assert_eq!(entry.rank, 42.0);
        assert_eq!(entry.timestamp, 1700000000);
    }

    #[test]
    fn test_parse_line_invalid() {
        assert!(FasdBackend::parse_line("invalid").is_none());
    }
}
