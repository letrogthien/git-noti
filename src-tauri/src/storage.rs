use crate::config::AppConfig;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

pub fn config_file_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("io", "gitnoti", "git-noti")?;
    Some(dirs.config_dir().join("config.json"))
}

pub fn load_config() -> AppConfig {
    let Some(path) = config_file_path() else {
        return AppConfig::default();
    };
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|e| {
            tracing::warn!("Failed to parse config at {:?}: {}", path, e);
            AppConfig::default()
        }),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path =
        config_file_path().ok_or_else(|| "Unable to determine config directory".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {}", e))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    // Write atomically via temp file in same directory
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json).map_err(|e| format!("Failed to write config: {}", e))?;

    // Restrict permissions on Unix (owner read/write only) since tokens are stored locally
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
    }

    fs::rename(&tmp_path, &path).map_err(|e| format!("Failed to finalize config save: {}", e))?;
    Ok(())
}
