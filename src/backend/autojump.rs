//! autojump backend (https://github.com/wting/autojump)
//!
//! Reads the autojump database from ~/.local/share/autojump/autojump.txt
//! Format: rank\tpath

use crate::backend::JumpBackend;
use crate::entry::Entry;
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Backend for autojump
pub struct AutojumpBackend;

impl JumpBackend for AutojumpBackend {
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
        let now = Self::now();

        for line in content.lines() {
            if let Some(entry) = Self::parse_line(line, now) {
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
        dirs::data_local_dir().map(|d| d.join("autojump").join("autojump.txt"))
    }

    fn serialize_entry(entry: &Entry) -> String {
        // autojump format: rank\tpath (no timestamp)
        format!("{}\t{}", entry.rank, entry.path.display())
    }
}

impl AutojumpBackend {
    /// Parse a single line from the autojump database
    /// Format: rank\tpath
    fn parse_line(line: &str, now: u64) -> Option<Entry> {
        let parts: Vec<&str> = line.splitn(2, '\t').collect();
        if parts.len() >= 2 {
            let rank = parts[0].parse::<f64>().ok()?;
            let path = PathBuf::from(parts[1]);
            // autojump doesn't store timestamps, use current time
            Some(Entry::new(path, rank, now))
        } else {
            None
        }
    }

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        let now = 1700000000;
        let entry = AutojumpBackend::parse_line("42.5\t/home/user/projects", now).unwrap();
        assert_eq!(entry.path, PathBuf::from("/home/user/projects"));
        assert_eq!(entry.rank, 42.5);
        assert_eq!(entry.timestamp, now);
    }

    #[test]
    fn test_parse_line_invalid() {
        let now = 1700000000;
        assert!(AutojumpBackend::parse_line("invalid", now).is_none());
    }
}
