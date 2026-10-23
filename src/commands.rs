use crate::adb::AdbManager;
use crate::bootstrap::BootstrapManager;
use crate::fdroid::{FDroidApp, FDroidParser};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AppCommandResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

pub struct AppState {
    pub parser: FDroidParser,
    pub adb_manager: AdbManager,
    pub bootstrapper: BootstrapManager,
}

impl AppState {
    pub fn new(cache_dir: &str, runtime_dir: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            parser: FDroidParser::new(cache_dir)?,
            adb_manager: AdbManager::new("adb"),
            bootstrapper: BootstrapManager::new(runtime_dir),
        })
    }

    pub fn search_apps(&self, apps: &[FDroidApp], query: &str) -> Vec<FDroidApp> {
        FDroidParser::filter_apps(apps, query)
    }

    pub fn install_apk(&self, apk_path: &std::path::Path) -> Result<String, String> {
        self.adb_manager
            .install_apk(apk_path)
            .map_err(|e| e.to_string())
    }

    pub fn launch_app(&self, package_name: &str) -> Result<String, String> {
        self.adb_manager
            .launch_app(package_name, None)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_initialization() {
        let temp_dir = tempfile::tempdir().unwrap();
        let cache_path = temp_dir.path().join("cache");
        let runtime_path = temp_dir.path().join("runtime");

        let state = AppState::new(
            cache_path.to_str().unwrap(),
            runtime_path.to_str().unwrap(),
        )
        .unwrap();

        assert_eq!(state.adb_manager.adb_path(), "adb");
    }
}
