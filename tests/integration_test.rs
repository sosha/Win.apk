use win_android_fdroid::{
    adb::{AdbManager, ScrcpyManager},
    bootstrap::{BootstrapManager, RuntimeStatus},
    commands::AppState,
    fdroid::FDroidParser,
};

#[tokio::test]
async fn test_full_integration_pipeline() {
    let temp_dir = tempfile::tempdir().unwrap();
    let cache_dir = temp_dir.path().join("cache");
    let runtime_dir = temp_dir.path().join("runtime");

    // 1. Initialize Bootstrap Engine & Config
    let bootstrapper = BootstrapManager::new(&runtime_dir);
    let status = bootstrapper.check_status().await;
    assert_eq!(status, RuntimeStatus::NotInstalled);

    let mut config = bootstrapper.load_config().unwrap();
    assert_eq!(config.runtime_port, 58526);
    config.runtime_port = 58530;
    bootstrapper.save_config(&config).unwrap();
    let updated_config = bootstrapper.load_config().unwrap();
    assert_eq!(updated_config.runtime_port, 58530);

    // 2. Initialize F-Droid Parser & Parse Index v2
    let parser = FDroidParser::new(&cache_dir).unwrap();
    let v2_index_sample = r#"{
        "repo": { "name": { "en-US": "Test Market Repo" } },
        "packages": {
            "com.example.app": {
                "metadata": {
                    "name": { "en-US": "Sample App" },
                    "summary": { "en-US": "Awesome sample app" }
                },
                "versions": {
                    "v1": {
                        "file": { "name": "sample.apk" },
                        "manifest": { "versionCode": 100, "versionName": "1.0.0" }
                    }
                }
            }
        }
    }"#;

    let apps = parser.parse_v2_json(v2_index_sample, None).unwrap();
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].package_name, "com.example.app");

    // 3. App State & Search Commands
    let app_state = AppState::new(
        cache_dir.to_str().unwrap(),
        runtime_dir.to_str().unwrap(),
    )
    .unwrap();

    let search_results = app_state.search_apps(&apps, "Sample");
    assert_eq!(search_results.len(), 1);

    // 4. ADB & Scrcpy Manager Setup
    let adb = AdbManager::new("adb").with_device_id("127.0.0.1:58530");
    assert_eq!(adb.adb_path(), "adb");

    let scrcpy = ScrcpyManager::new("scrcpy");
    assert_eq!(scrcpy.launch_display("127.0.0.1:58530", "Test Window").is_err(), true); // Expected err: executable missing in test environment
}
