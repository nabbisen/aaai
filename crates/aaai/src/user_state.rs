//! Shared resolution for aaai's OS-level user-state files.

use std::ffi::OsString;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

const TEST_STATE_DIR_ENV: &str = "AAAI_TEST_STATE_DIR";

/// Set once by a process that has declared itself a test. See
/// [`refuse_os_state_for_this_process`].
static REFUSE_OS_STATE: AtomicBool = AtomicBool::new(false);

/// RFC 106 Unit B, B0c — a backstop that does not depend on knowing every door.
///
/// After this call, resolving the operator's real config directory
/// (`prefs.yaml`, `profiles.yaml`, `history.jsonl`) **panics**, unless
/// `AAAI_TEST_STATE_DIR` is set. Every file of operator state resolves through
/// [`UserStatePaths::resolve`], so no read or write of it can happen in this
/// process by any route, named or not.
///
/// Only a test calls this (the GUI's `App` constructor does, under
/// `cfg(test)`). Production never does, and nothing changes when it is not
/// called.
#[doc(hidden)]
pub fn refuse_os_state_for_this_process() {
    REFUSE_OS_STATE.store(true, Ordering::SeqCst);
}

/// The panic itself, on plain inputs so it can be tested without touching the
/// process-wide switch.
fn refuse_if_declared(
    refuse: bool,
    has_override: bool,
    would_resolve: impl FnOnce() -> Option<PathBuf>,
) {
    if refuse && !has_override {
        let path = would_resolve()
            .map(|d| d.join("aaai").display().to_string())
            .unwrap_or_else(|| "(the OS config directory)".into());
        panic!(
            "refused to resolve the operator's state directory {path}: this process declared \
             itself a test (refuse_os_state_for_this_process) and {TEST_STATE_DIR_ENV} is not \
             set. Point {TEST_STATE_DIR_ENV} at a scratch directory, or route the write through \
             the App's recording choke points."
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UserStatePaths {
    root: PathBuf,
}

impl UserStatePaths {
    pub(crate) fn resolve() -> anyhow::Result<Self> {
        let override_root = std::env::var_os(TEST_STATE_DIR_ENV);
        refuse_if_declared(
            REFUSE_OS_STATE.load(Ordering::SeqCst),
            override_root.is_some(),
            dirs::config_dir,
        );
        Self::resolve_from(override_root, dirs::config_dir)
    }

    #[cfg(test)]
    pub(crate) fn from_root(root: impl Into<PathBuf>) -> anyhow::Result<Self> {
        Self::from_override(root.into().into_os_string())
    }

    fn resolve_from<F>(
        override_root: Option<OsString>,
        default_config_dir: F,
    ) -> anyhow::Result<Self>
    where
        F: FnOnce() -> Option<PathBuf>,
    {
        if let Some(root) = override_root {
            return Self::from_override(root);
        }

        let root = default_config_dir()
            .ok_or_else(|| anyhow::anyhow!("Cannot determine OS config directory"))?
            .join("aaai");
        Ok(Self { root })
    }

    fn from_override(root: OsString) -> anyhow::Result<Self> {
        let root = PathBuf::from(root);
        if root.as_os_str().is_empty() {
            anyhow::bail!("{TEST_STATE_DIR_ENV} must not be empty");
        }
        if !root.is_absolute() {
            anyhow::bail!("{TEST_STATE_DIR_ENV} must be an absolute path");
        }
        Ok(Self { root })
    }

    #[cfg(test)]
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn history(&self) -> PathBuf {
        self.root.join("history.jsonl")
    }

    pub(crate) fn profiles(&self) -> PathBuf {
        self.root.join("profiles.yaml")
    }

    pub(crate) fn prefs(&self) -> PathBuf {
        self.root.join("prefs.yaml")
    }

    pub(crate) fn ensure_for_write(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.root)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
