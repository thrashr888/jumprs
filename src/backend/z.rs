//! z backend (https://github.com/rupa/z)
//!
//! Reads the z database from ~/.z
//! Format: path|rank|timestamp

use crate::backend::JumpBackend;
use crate::entry::Entry;
use crate::error::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Backend for z (rupa/z)
pub struct ZBackend;

impl JumpBackend for ZBackend {
    fn load() -> Result<Vec<Entry>> {
        Self::load_from(Self::default_path())
    }

    fn load_from(path: PathBuf) -> Result<Vec<Entry>> {
        if !path.exists() {
            // Return empty vec for non-existent database (will be created on save)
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
        let path = Self::default_path();
        Self::save_to(&path, entries)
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
        dirs::home_dir().map(|h| h.join(".z"))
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

impl ZBackend {
    /// Get the default path (non-Option version for convenience)
    pub fn default_path() -> PathBuf {
        <Self as JumpBackend>::default_path().unwrap_or_else(|| PathBuf::from("~/.z"))
    }

    /// Parse a single line from the z database
    /// Format: path|rank|timestamp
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
        let entry = ZBackend::parse_line("/home/user/projects|42|1700000000").unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/projects"));
        assert_eq!(entry.rank, 42.0);
        assert_eq!(entry.timestamp, 1700000000);
    }

    #[test]
    fn test_parse_line_invalid() {
        assert!(ZBackend::parse_line("invalid").is_none());
        assert!(ZBackend::parse_line("/path|notanumber|123").is_none());
    }

    #[test]
    fn test_parse_line_with_special_chars() {
        let entry = ZBackend::parse_line("/home/user/my project|10|1700000000").unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/my project"));
    }
}
