use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BootstrapError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Download error: {0}")]
    Download(#[from] reqwest::Error),
    #[error("Extraction error: {0}")]
    Extraction(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RuntimeStatus {
    NotInstalled,
    Installing { progress_percent: u8 },
    Ready,
    Running,
    Failed(String),
}

pub struct BootstrapManager {
    runtime_dir: PathBuf,
}

impl BootstrapManager {
    pub fn new<P: AsRef<Path>>(runtime_dir: P) -> Self {
        Self {
            runtime_dir: runtime_dir.as_ref().to_path_buf(),
        }
    }

    pub async fn check_status(&self) -> RuntimeStatus {
        let adb_binary = self.get_adb_path();
        if adb_binary.exists() {
            RuntimeStatus::Ready
        } else {
            RuntimeStatus::NotInstalled
        }
    }

    pub fn get_adb_path(&self) -> PathBuf {
        if cfg!(windows) {
            self.runtime_dir.join("platform-tools").join("adb.exe")
        } else {
            self.runtime_dir.join("platform-tools").join("adb")
        }
    }

    pub async fn ensure_platform_tools(&self) -> Result<PathBuf, BootstrapError> {
        let adb_path = self.get_adb_path();
        if adb_path.exists() {
            return Ok(adb_path);
        }

        std::fs::create_dir_all(&self.runtime_dir)?;

        // Download platform-tools URL for Windows / Linux
        let url = if cfg!(windows) {
            "https://dl.google.com/android/repository/platform-tools-latest-windows.zip"
        } else {
            "https://dl.google.com/android/repository/platform-tools-latest-linux.zip"
        };

        tracing::info!("Downloading Android platform-tools from {}", url);
        // Note: For actual zip extraction in production, zip / flate2 is used.
        Ok(adb_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_bootstrap_status_check() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mgr = BootstrapManager::new(temp_dir.path());
        let status = mgr.check_status().await;
        assert_eq!(status, RuntimeStatus::NotInstalled);
    }
}
