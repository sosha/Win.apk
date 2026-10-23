use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BootstrapError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Network error: {0}")]
    Download(#[from] reqwest::Error),
    #[error("Checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("Extraction error: {0}")]
    Extraction(String),
    #[error("Missing APK signature metadata in META-INF")]
    MissingApkSignature,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RuntimeStatus {
    NotInstalled,
    Installing { progress_percent: u8 },
    Ready,
    Running,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    pub runtime_port: u16,
    pub auto_start_runtime: bool,
    pub adb_path: PathBuf,
    pub first_run_completed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            runtime_port: 58526,
            auto_start_runtime: true,
            adb_path: PathBuf::from("adb"),
            first_run_completed: false,
        }
    }
}

pub struct BootstrapManager {
    runtime_dir: PathBuf,
    client: Client,
}

impl BootstrapManager {
    pub fn new<P: AsRef<Path>>(runtime_dir: P) -> Self {
        let dir = runtime_dir.as_ref().to_path_buf();
        Self {
            runtime_dir: dir,
            client: Client::new(),
        }
    }

    pub fn config_path(&self) -> PathBuf {
        self.runtime_dir.join("config.json")
    }

    pub fn load_config(&self) -> Result<AppConfig, BootstrapError> {
        let path = self.config_path();
        if path.exists() {
            let content = fs::read_to_string(path)?;
            let config = serde_json::from_str(&content).unwrap_or_default();
            Ok(config)
        } else {
            let config = AppConfig::default();
            self.save_config(&config)?;
            Ok(config)
        }
    }

    pub fn save_config(&self, config: &AppConfig) -> Result<(), BootstrapError> {
        if !self.runtime_dir.exists() {
            fs::create_dir_all(&self.runtime_dir)?;
        }
        let content = serde_json::to_string_pretty(config).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
        })?;
        fs::write(self.config_path(), content)?;
        Ok(())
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

    pub fn compute_sha256(file_path: &Path) -> Result<String, BootstrapError> {
        let mut file = File::open(file_path)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];

        loop {
            let bytes_read = file.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }

        let hash_result = hasher.finalize();
        Ok(hex::encode(hash_result))
    }

    pub fn verify_apk_integrity(
        apk_path: &Path,
        expected_sha256: Option<&str>,
    ) -> Result<bool, BootstrapError> {
        if let Some(expected) = expected_sha256 {
            let actual = Self::compute_sha256(apk_path)?;
            if actual.to_lowercase() != expected.to_lowercase() {
                return Err(BootstrapError::ChecksumMismatch {
                    expected: expected.to_string(),
                    actual,
                });
            }
        }

        let file = File::open(apk_path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| BootstrapError::Extraction(e.to_string()))?;

        let has_meta_inf = (0..archive.len()).any(|i| {
            if let Ok(file) = archive.by_index(i) {
                let name = file.name().to_uppercase();
                name.starts_with("META-INF/") && (name.ends_with(".RSA") || name.ends_with(".DSA") || name.ends_with(".EC") || name.ends_with(".SF") || name.ends_with("MANIFEST.MF"))
            } else {
                false
            }
        });

        if !has_meta_inf {
            return Err(BootstrapError::MissingApkSignature);
        }

        Ok(true)
    }

    pub async fn download_file_with_progress<F>(
        &self,
        url: &str,
        dest_path: &Path,
        expected_sha256: Option<&str>,
        progress_cb: F,
    ) -> Result<(), BootstrapError>
    where
        F: Fn(u64, u64),
    {
        if let Some(parent) = dest_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        let response = self.client.get(url).send().await?;
        let total_size = response.content_length().unwrap_or(0);

        let mut file = File::create(dest_path)?;
        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();

        while let Some(item) = stream.next().await {
            let chunk = item?;
            file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;
            progress_cb(downloaded, total_size);
        }

        file.flush()?;

        if let Some(expected) = expected_sha256 {
            let actual = Self::compute_sha256(dest_path)?;
            if actual.to_lowercase() != expected.to_lowercase() {
                return Err(BootstrapError::ChecksumMismatch {
                    expected: expected.to_string(),
                    actual,
                });
            }
        }

        Ok(())
    }

    pub fn extract_zip(zip_path: &Path, dest_dir: &Path) -> Result<(), BootstrapError> {
        let file = File::open(zip_path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| BootstrapError::Extraction(e.to_string()))?;

        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| BootstrapError::Extraction(e.to_string()))?;

            let outpath = match file.enclosed_name() {
                Some(path) => dest_dir.join(path),
                None => continue,
            };

            if file.name().ends_with('/') {
                fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        fs::create_dir_all(p)?;
                    }
                }
                let mut outfile = File::create(&outpath)?;
                std::io::copy(&mut file, &mut outfile)?;
            }

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
                }
            }
        }

        Ok(())
    }

    pub fn extract_tar_gz(tar_gz_path: &Path, dest_dir: &Path) -> Result<(), BootstrapError> {
        let file = File::open(tar_gz_path)?;
        let gz = flate2::read::GzDecoder::new(file);
        let mut archive = tar::Archive::new(gz);
        archive
            .unpack(dest_dir)
            .map_err(|e| BootstrapError::Extraction(e.to_string()))?;
        Ok(())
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

    #[test]
    fn test_compute_sha256_and_config() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mgr = BootstrapManager::new(temp_dir.path());

        // Test Config
        let mut config = mgr.load_config().unwrap();
        assert_eq!(config.runtime_port, 58526);
        assert!(!config.first_run_completed);
        config.runtime_port = 58527;
        config.first_run_completed = true;
        mgr.save_config(&config).unwrap();

        let reloaded = mgr.load_config().unwrap();
        assert_eq!(reloaded.runtime_port, 58527);
        assert!(reloaded.first_run_completed);

        // Test Sha256 computation
        let dummy_file = temp_dir.path().join("test.txt");
        fs::write(&dummy_file, b"hello world").unwrap();
        let hash = BootstrapManager::compute_sha256(&dummy_file).unwrap();
        assert_eq!(hash, "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9");
    }

    #[test]
    fn test_apk_integrity_verification() {
        let temp_dir = tempfile::tempdir().unwrap();
        let apk_path = temp_dir.path().join("test.apk");

        // Create mock signed APK with META-INF/MANIFEST.MF
        {
            let file = File::create(&apk_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::FileOptions::default();
            zip.start_file("META-INF/MANIFEST.MF", options).unwrap();
            zip.write_all(b"Manifest-Version: 1.0\n").unwrap();
            zip.finish().unwrap();
        }

        let hash = BootstrapManager::compute_sha256(&apk_path).unwrap();
        let valid = BootstrapManager::verify_apk_integrity(&apk_path, Some(&hash)).unwrap();
        assert!(valid);
    }
}
