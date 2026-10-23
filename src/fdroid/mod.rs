pub mod v1;
pub mod v2;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum FDroidError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Reqwest error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("App not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FDroidApp {
    pub package_name: String,
    pub name: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub version_code: u64,
    pub version_name: String,
    pub apk_name: String,
    pub download_url: String,
}

pub struct FDroidParser {
    pub cache_dir: PathBuf,
    pub default_repo_url: String,
}

impl FDroidParser {
    pub fn new<P: AsRef<Path>>(cache_dir: P) -> Result<Self, FDroidError> {
        let path = cache_dir.as_ref().to_path_buf();
        if !path.exists() {
            fs::create_dir_all(&path)?;
        }
        Ok(Self {
            cache_dir: path,
            default_repo_url: "https://f-droid.org/repo".to_string(),
        })
    }

    pub fn parse_v1_json(&self, json_content: &str, base_url: Option<&str>) -> Result<Vec<FDroidApp>, FDroidError> {
        let v1: v1::FDroidV1Index = serde_json::from_str(json_content)?;
        let base = base_url.unwrap_or(&self.default_repo_url).trim_end_matches('/');

        let mut apps = Vec::new();
        for app in v1.apps {
            let pkg_list = v1.packages.get(&app.package_name);
            let latest_pkg = pkg_list.and_then(|pkgs| pkgs.iter().max_by_key(|p| p.version_code));

            if let Some(pkg) = latest_pkg {
                let download_url = format!("{}/{}", base, pkg.apk_name);
                let icon_url = app.icon.as_ref().map(|i| format!("{}/icons/{}", base, i));

                apps.push(FDroidApp {
                    package_name: app.package_name.clone(),
                    name: app.name.unwrap_or_else(|| app.package_name.clone()),
                    summary: app.summary,
                    description: app.description,
                    icon_url,
                    version_code: pkg.version_code,
                    version_name: pkg.version_name.clone(),
                    apk_name: pkg.apk_name.clone(),
                    download_url,
                });
            }
        }
        Ok(apps)
    }

    pub fn parse_v2_json(&self, json_content: &str, base_url: Option<&str>) -> Result<Vec<FDroidApp>, FDroidError> {
        let v2: v2::FDroidV2Index = serde_json::from_str(json_content)?;
        let base = base_url.unwrap_or(&self.default_repo_url).trim_end_matches('/');

        let mut apps = Vec::new();
        for (pkg_name, entry) in v2.packages {
            let name = entry
                .metadata
                .name
                .get("en-US")
                .or_else(|| entry.metadata.name.values().next())
                .cloned()
                .unwrap_or_else(|| pkg_name.clone());

            let summary = entry
                .metadata
                .summary
                .get("en-US")
                .or_else(|| entry.metadata.summary.values().next())
                .cloned();

            let description = entry
                .metadata
                .description
                .get("en-US")
                .or_else(|| entry.metadata.description.values().next())
                .cloned();

            let icon_name = entry
                .metadata
                .icon
                .get("en-US")
                .or_else(|| entry.metadata.icon.values().next())
                .map(|i| i.name.clone());

            let icon_url = icon_name.map(|i| format!("{}/icons/{}", base, i));

            if let Some(latest_version) = entry
                .versions
                .values()
                .max_by_key(|v| v.manifest.version_code)
            {
                let download_url = format!("{}/{}", base, latest_version.file.name);

                apps.push(FDroidApp {
                    package_name: pkg_name,
                    name,
                    summary,
                    description,
                    icon_url,
                    version_code: latest_version.manifest.version_code,
                    version_name: latest_version.manifest.version_name.clone(),
                    apk_name: latest_version.file.name.clone(),
                    download_url,
                });
            }
        }
        Ok(apps)
    }

    pub fn filter_apps(apps: &[FDroidApp], query: &str) -> Vec<FDroidApp> {
        let q = query.to_lowercase();
        apps.iter()
            .filter(|app| {
                app.name.to_lowercase().contains(&q)
                    || app.package_name.to_lowercase().contains(&q)
                    || app
                        .summary
                        .as_ref()
                        .map(|s| s.to_lowercase().contains(&q))
                        .unwrap_or(false)
            })
            .cloned()
            .collect()
    }
}

pub struct AutoUpdateManager;

impl AutoUpdateManager {
    pub fn find_pending_updates(
        installed_packages: &HashMap<String, u64>,
        repo_apps: &[FDroidApp],
    ) -> Vec<FDroidApp> {
        repo_apps
            .iter()
            .filter(|app| {
                if let Some(&installed_vc) = installed_packages.get(&app.package_name) {
                    app.version_code > installed_vc
                } else {
                    false
                }
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_v1_json() {
        let v1_json = r#"{
            "repo": { "name": "F-Droid Test Repo" },
            "apps": [
                {
                    "packageName": "org.example.app",
                    "name": "Example App",
                    "summary": "An example app",
                    "icon": "icon.png"
                }
            ],
            "packages": {
                "org.example.app": [
                    {
                        "packageName": "org.example.app",
                        "versionCode": 100,
                        "versionName": "1.0.0",
                        "apkName": "org.example.app_100.apk"
                    }
                ]
            }
        }"#;

        let parser = FDroidParser::new("./cache").unwrap();
        let apps = parser.parse_v1_json(v1_json, None).unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].package_name, "org.example.app");
        assert_eq!(apps[0].name, "Example App");
        assert_eq!(apps[0].version_code, 100);
        assert_eq!(apps[0].download_url, "https://f-droid.org/repo/org.example.app_100.apk");
    }

    #[test]
    fn test_parse_v2_json() {
        let v2_json = r#"{
            "repo": { "name": { "en-US": "F-Droid V2 Repo" } },
            "packages": {
                "org.test.v2app": {
                    "metadata": {
                        "name": { "en-US": "V2 App" },
                        "summary": { "en-US": "V2 Summary" },
                        "icon": { "en-US": { "name": "ic.png" } }
                    },
                    "versions": {
                        "v1": {
                            "file": { "name": "v2app.apk" },
                            "manifest": { "versionCode": 200, "versionName": "2.0.0" }
                        }
                    }
                }
            }
        }"#;

        let parser = FDroidParser::new("./cache").unwrap();
        let apps = parser.parse_v2_json(v2_json, None).unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].package_name, "org.test.v2app");
        assert_eq!(apps[0].name, "V2 App");
        assert_eq!(apps[0].version_code, 200);

        let filtered = FDroidParser::filter_apps(&apps, "V2");
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_auto_update_manager() {
        let mut installed = HashMap::new();
        installed.insert("org.test.v2app".to_string(), 100); // Installed version 100

        let app = FDroidApp {
            package_name: "org.test.v2app".to_string(),
            name: "V2 App".to_string(),
            summary: None,
            description: None,
            icon_url: None,
            version_code: 200, // Available version 200
            version_name: "2.0.0".to_string(),
            apk_name: "v2app.apk".to_string(),
            download_url: "https://f-droid.org/repo/v2app.apk".to_string(),
        };

        let updates = AutoUpdateManager::find_pending_updates(&installed, &[app]);
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].package_name, "org.test.v2app");
    }
}
