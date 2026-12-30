#[cfg(target_os = "linux")]
mod platform {
    use directories::BaseDirs;
    use std::fs;
    use std::path::PathBuf;

    fn desktop_entry_path() -> Result<PathBuf, String> {
        let base = BaseDirs::new().ok_or_else(|| "Cannot locate config directory".to_string())?;
        Ok(base.config_dir().join("autostart").join("git-noti.desktop"))
    }

    pub fn is_enabled() -> bool {
        desktop_entry_path().map(|p| p.exists()).unwrap_or(false)
    }

    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        let path = desktop_entry_path()?;
        if !enabled {
            match fs::remove_file(&path) {
                Ok(()) => return Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => return Err(format!("Failed to disable autostart: {}", e)),
            }
        }

        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to locate executable path: {}", e))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create autostart directory: {}", e))?;
        }
        let content = build_desktop_entry(&exe.to_string_lossy());
        fs::write(&path, content).map_err(|e| format!("Failed to write autostart entry: {}", e))
    }

    pub(super) fn build_desktop_entry(exe_path: &str) -> String {
        format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Version=1.0\n\
             Name=GitNoti\n\
             Comment=Background GitLab notification daemon\n\
             Exec=\"{}\"\n\
             Icon=git-noti\n\
             Terminal=false\n\
             Categories=Utility;Development;\n\
             X-GNOME-Autostart-enabled=true\n",
            exe_path
        )
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE_NAME: &str = "GitNoti";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn is_enabled() -> bool {
        Command::new("reg")
            .args(["query", RUN_KEY, "/v", VALUE_NAME])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        if !enabled {
            let output = Command::new("reg")
                .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Failed to run reg.exe: {}", e))?;
            if output.status.success() || !is_enabled() {
                return Ok(());
            }
            return Err("Failed to remove Windows startup entry".to_string());
        }

        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to locate executable path: {}", e))?;
        let quoted = format!("\"{}\"", exe.to_string_lossy());
        let output = Command::new("reg")
            .args([
                "add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", &quoted, "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to run reg.exe: {}", e))?;
        if output.status.success() {
            Ok(())
        } else {
            Err("Failed to add Windows startup entry".to_string())
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod platform {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set_enabled(_enabled: bool) -> Result<(), String> {
        Err("Launch at login is only supported on Linux and Windows".to_string())
    }
}

pub fn is_enabled() -> bool {
    platform::is_enabled()
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    platform::set_enabled(enabled)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::platform::build_desktop_entry;

    #[test]
    fn test_desktop_entry_format() {
        let entry = build_desktop_entry("/usr/bin/git-noti");
        assert!(entry.contains("Name=GitNoti"));
        assert!(entry.contains("Exec=\"/usr/bin/git-noti\""));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }
}
