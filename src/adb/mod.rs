use std::path::Path;
use std::process::{Child, Command};
use std::thread;
use std::time::Duration;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AdbError {
    #[error("ADB execution error: {0}")]
    Execution(#[from] std::io::Error),
    #[error("ADB command failed with output: {0}")]
    CommandFailed(String),
    #[error("No active Android device found")]
    DeviceNotFound,
    #[error("Connection timed out after {0} retries")]
    ConnectionTimeout(u32),
}

#[derive(Debug, Clone)]
pub struct AdbManager {
    adb_path: String,
    device_id: Option<String>,
}

impl AdbManager {
    pub fn new(adb_path: impl Into<String>) -> Self {
        Self {
            adb_path: adb_path.into(),
            device_id: None,
        }
    }

    pub fn with_device_id(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = Some(device_id.into());
        self
    }

    pub fn adb_path(&self) -> &str {
        &self.adb_path
    }

    fn build_command(&self) -> Command {
        let mut cmd = Command::new(&self.adb_path);
        if let Some(ref id) = self.device_id {
            cmd.arg("-s").arg(id);
        }
        cmd
    }

    pub fn connect(&self, addr: &str) -> Result<bool, AdbError> {
        let mut cmd = Command::new(&self.adb_path);
        cmd.arg("connect").arg(addr);

        let output = cmd.output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(output.status.success() && (stdout.contains("connected") || stdout.contains("already connected")))
    }

    pub fn connect_with_retry(&self, addr: &str, max_retries: u32, delay_ms: u64) -> Result<bool, AdbError> {
        for attempt in 1..=max_retries {
            tracing::info!("Connecting to ADB device at {} (attempt {}/{})", addr, attempt, max_retries);
            if let Ok(true) = self.connect(addr) {
                return Ok(true);
            }
            thread::sleep(Duration::from_millis(delay_ms));
        }
        Err(AdbError::ConnectionTimeout(max_retries))
    }

    pub fn check_device_online(&self) -> Result<bool, AdbError> {
        let mut cmd = Command::new(&self.adb_path);
        cmd.arg("devices");

        let output = cmd.output()?;
        if !output.status.success() {
            return Ok(false);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let online = stdout.lines().skip(1).any(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            parts.len() >= 2 && parts[1] == "device"
        });

        Ok(online)
    }

    pub fn install_apk(&self, apk_path: &Path) -> Result<String, AdbError> {
        let mut cmd = self.build_command();
        cmd.arg("install").arg("-r").arg("-g").arg(apk_path);

        let output = cmd.output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if !output.status.success() || stdout.contains("Failure") {
            return Err(AdbError::CommandFailed(format!("{}\n{}", stdout, stderr)));
        }

        Ok(stdout)
    }

    pub fn launch_app(&self, package_name: &str, activity_name: Option<&str>) -> Result<String, AdbError> {
        let mut cmd = self.build_command();
        cmd.arg("shell");

        if let Some(act) = activity_name {
            cmd.arg("am").arg("start").arg("-n").arg(format!("{}/{}", package_name, act));
        } else {
            cmd.arg("monkey")
                .arg("-p")
                .arg(package_name)
                .arg("-c")
                .arg("android.intent.category.LAUNCHER")
                .arg("1");
        }

        let output = cmd.output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();

        if !output.status.success() {
            return Err(AdbError::CommandFailed(stdout));
        }

        Ok(stdout)
    }

    pub fn get_installed_packages(&self) -> Result<Vec<String>, AdbError> {
        let mut cmd = self.build_command();
        cmd.arg("shell").arg("pm").arg("list").arg("packages");

        let output = cmd.output()?;
        if !output.status.success() {
            return Err(AdbError::CommandFailed(String::from_utf8_lossy(&output.stderr).to_string()));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let packages = stdout
            .lines()
            .filter_map(|line| line.strip_prefix("package:").map(|p| p.trim().to_string()))
            .collect();

        Ok(packages)
    }
}

#[derive(Debug, Clone)]
pub struct ScrcpyConfig {
    pub enable_audio: bool,
    pub audio_codec: String,
    pub audio_buffer_ms: u32,
    pub gamepad_xinput: bool,
    pub always_on_top: bool,
}

impl Default for ScrcpyConfig {
    fn default() -> Self {
        Self {
            enable_audio: true,
            audio_codec: "opus".to_string(),
            audio_buffer_ms: 50,
            gamepad_xinput: true,
            always_on_top: true,
        }
    }
}

pub struct ScrcpyManager {
    scrcpy_path: String,
}

impl ScrcpyManager {
    pub fn new(scrcpy_path: impl Into<String>) -> Self {
        Self {
            scrcpy_path: scrcpy_path.into(),
        }
    }

    pub fn launch_display(&self, serial: &str, window_title: &str) -> Result<Child, AdbError> {
        self.launch_display_with_config(serial, window_title, &ScrcpyConfig::default())
    }

    pub fn launch_display_with_config(
        &self,
        serial: &str,
        window_title: &str,
        config: &ScrcpyConfig,
    ) -> Result<Child, AdbError> {
        let mut cmd = Command::new(&self.scrcpy_path);
        cmd.arg(format!("--serial={}", serial))
            .arg(format!("--window-title={}", window_title));

        if config.always_on_top {
            cmd.arg("--always-on-top");
        }

        if config.enable_audio {
            cmd.arg(format!("--audio-codec={}", config.audio_codec))
                .arg(format!("--audio-buffer={}", config.audio_buffer_ms));
        } else {
            cmd.arg("--no-audio");
        }

        if config.gamepad_xinput {
            cmd.arg("--gamepad=uhid");
        }

        let child = cmd.spawn()?;
        Ok(child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adb_manager_builder() {
        let mgr = AdbManager::new("adb").with_device_id("127.0.0.1:58526");
        assert_eq!(mgr.adb_path(), "adb");
        assert_eq!(mgr.device_id.as_deref(), Some("127.0.0.1:58526"));
    }

    #[test]
    fn test_scrcpy_manager_creation() {
        let scrcpy = ScrcpyManager::new("scrcpy");
        assert_eq!(scrcpy.scrcpy_path, "scrcpy");
        let config = ScrcpyConfig::default();
        assert!(config.enable_audio);
        assert_eq!(config.audio_codec, "opus");
    }
}
