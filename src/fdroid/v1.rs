use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FDroidV1Index {
    pub repo: V1Repo,
    #[serde(default)]
    pub apps: Vec<V1App>,
    #[serde(default)]
    pub packages: HashMap<String, Vec<V1Package>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V1Repo {
    pub name: Option<String>,
    pub address: Option<String>,
    pub timestamp: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V1App {
    #[serde(rename = "packageName")]
    pub package_name: String,
    pub name: Option<String>,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V1Package {
    #[serde(rename = "packageName")]
    pub package_name: String,
    #[serde(rename = "versionCode")]
    pub version_code: u64,
    #[serde(rename = "versionName")]
    pub version_name: String,
    #[serde(rename = "apkName")]
    pub apk_name: String,
}
