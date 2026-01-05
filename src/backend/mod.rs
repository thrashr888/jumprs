//! Backend implementations for different directory jumpers

mod autojump;
mod fasd;
mod z;
mod zoxide;

pub use autojump::AutojumpBackend;
pub use fasd::FasdBackend;
pub use z::ZBackend;
pub use zoxide::ZoxideBackend;

use crate::entry::Entry;
use crate::error::Result;
use std::path::{Path, PathBuf};

/// Available backend types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backend {
    /// Auto-detect in priority order: zoxide → z → autojump → fasd
    #[default]
    Auto,
    /// zoxide (https://github.com/ajeetdsouza/zoxide)
    Zoxide,
    /// z (https://github.com/rupa/z)
    Z,
    /// autojump (https://github.com/wting/autojump)
    Autojump,
    /// fasd (https://github.com/clvv/fasd)
    Fasd,
}

impl Backend {
    /// Get the default database path for this backend
    pub fn default_path(&self) -> Option<PathBuf> {
        match self {
            Backend::Auto => None,
            Backend::Zoxide => ZoxideBackend::default_path(),
            Backend::Z => Some(ZBackend::default_path()),
            Backend::Autojump => AutojumpBackend::default_path(),
            Backend::Fasd => FasdBackend::default_path(),
        }
    }

    /// Check if this backend's database exists
    pub fn is_available(&self) -> bool {
        match self {
            Backend::Auto => Self::detect().is_some(),
            other => other.default_path().is_some_and(|p| p.exists()),
        }
    }

    /// Detect the first available backend in priority order
    pub fn detect() -> Option<Backend> {
        // Priority: zoxide → z → autojump → fasd
        [
            Backend::Zoxide,
            Backend::Z,
            Backend::Autojump,
            Backend::Fasd,
        ]
        .into_iter()
        .find(|backend| backend.is_available())
    }
}

/// Trait for backend implementations
pub trait JumpBackend {
    /// Load entries from the default database location
    fn load() -> Result<Vec<Entry>>;

    /// Load entries from a specific path
    fn load_from(path: PathBuf) -> Result<Vec<Entry>>;

    /// Save entries to the default database location
    fn save(entries: &[Entry]) -> Result<()>;

    /// Save entries to a specific path
    fn save_to(path: &Path, entries: &[Entry]) -> Result<()>;

    /// Get the default database path
    fn default_path() -> Option<PathBuf>;

    /// Serialize an entry to the backend's format
    fn serialize_entry(entry: &Entry) -> String;
}
