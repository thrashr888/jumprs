//! Directory entry with frecency scoring

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// A directory entry from a jump database
#[derive(Debug, Clone)]
pub struct Entry {
    /// The directory path
    pub path: PathBuf,
    /// Accumulated rank/frequency score
    pub rank: f64,
    /// Last access timestamp (Unix epoch seconds)
    pub timestamp: u64,
}

impl Entry {
    /// Create a new entry
    pub fn new(path: PathBuf, rank: f64, timestamp: u64) -> Self {
        Self {
            path,
            rank,
            timestamp,
        }
    }

    /// Calculate the frecency score for this entry
    ///
    /// Uses the formula from z.sh:
    /// `10000 * rank * (3.75 / ((0.0001 * dx + 1) + 0.25))`
    /// where `dx` is seconds since last access
    pub fn frecency(&self) -> f64 {
        self.frecency_at(Self::now())
    }

    /// Calculate frecency at a specific timestamp
    pub fn frecency_at(&self, now: u64) -> f64 {
        let dx = now.saturating_sub(self.timestamp) as f64;
        10000.0 * self.rank * (3.75 / ((0.0001 * dx + 1.0) + 0.25))
    }

    /// Get current Unix timestamp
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
    fn test_frecency_positive() {
        let entry = Entry::new(PathBuf::from("/test"), 100.0, 1700000000);
        assert!(entry.frecency_at(1700001000) > 0.0);
    }

    #[test]
    fn test_frecency_recency_matters() {
        let entry = Entry::new(PathBuf::from("/test"), 100.0, 1700000000);
        // More recent should have higher frecency
        assert!(entry.frecency_at(1700000100) > entry.frecency_at(1700001000));
    }

    #[test]
    fn test_frecency_rank_matters() {
        let high_rank = Entry::new(PathBuf::from("/test"), 100.0, 1700000000);
        let low_rank = Entry::new(PathBuf::from("/test"), 10.0, 1700000000);
        let now = 1700001000;
        assert!(high_rank.frecency_at(now) > low_rank.frecency_at(now));
    }
}
