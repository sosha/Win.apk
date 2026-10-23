use win_android_fdroid::{adb::AdbManager, bootstrap::BootstrapManager, fdroid::FDroidParser};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Windows Android F-Droid Launcher POC ===");

    // 1. Initialize F-Droid Parser
    let parser = FDroidParser::new("./cache")?;
    println!("[1/4] F-Droid Parser initialized. Cache dir: {:?}", parser.cache_dir);

    // Parse sample v2 index string
    let sample_v2_json = r#"{
        "repo": { "name": { "en-US": "F-Droid Main Repo" } },
        "packages": {
            "org.fdroid.fdroid": {
                "metadata": {
                    "name": { "en-US": "F-Droid Marketplace" },
                    "summary": { "en-US": "Open source Android app store" },
                    "icon": { "en-US": { "name": "ic_launcher.png" } }
                },
                "versions": {
                    "v1": {
                        "file": { "name": "org.fdroid.fdroid_1018000.apk" },
                        "manifest": { "versionCode": 1018000, "versionName": "1.18.0" }
                    }
                }
            }
        }
    }"#;

    let apps = parser.parse_v2_json(sample_v2_json, None)?;
    println!("[2/4] Successfully parsed F-Droid v2 index. Found {} apps.", apps.len());
    if let Some(app) = apps.first() {
        println!("      - Name: {}", app.name);
        println!("      - Package: {}", app.package_name);
        println!("      - Version: {} ({})", app.version_name, app.version_code);
        println!("      - Download URL: {}", app.download_url);
    }

    // 3. Initialize Bootstrapper
    let bootstrapper = BootstrapManager::new("./runtime");
    let status = bootstrapper.check_status().await;
    println!("[3/4] Bootstrap Runtime status: {:?}", status);

    // 4. Initialize ADB Manager
    let adb_mgr = AdbManager::new("adb");
    println!("[4/4] ADB Manager ready with executable target: '{}'", adb_mgr.adb_path());
    match adb_mgr.check_device_online() {
        Ok(online) => println!("      - Active Android runtime connected: {}", online),
        Err(e) => println!("      - Active Android runtime check result: {}", e),
    }

    println!("\n=== Setup and Core Infrastructure Ready! ===");
    Ok(())
}
