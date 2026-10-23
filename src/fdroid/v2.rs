use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FDroidV2Index {
    pub repo: V2Repo,
    #[serde(default)]
    pub packages: HashMap<String, V2PackageEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2Repo {
    #[serde(default)]
    pub name: HashMap<String, String>,
    pub address: Option<String>,
    pub timestamp: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2PackageEntry {
    pub metadata: V2Metadata,
    #[serde(default)]
    pub versions: HashMap<String, V2Version>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2Metadata {
    #[serde(default)]
    pub name: HashMap<String, String>,
    #[serde(default)]
    pub summary: HashMap<String, String>,
    #[serde(default)]
    pub description: HashMap<String, String>,
    #[serde(default)]
    pub icon: HashMap<String, V2Icon>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2Icon {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2Version {
    pub file: V2File,
    pub manifest: V2Manifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2File {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct V2Manifest {
    #[serde(rename = "versionCode")]
    pub version_code: u64,
    #[serde(rename = "versionName")]
    pub version_name: String,
}
