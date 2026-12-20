use std::env;

use std::fs;
use std::path::PathBuf;

use crate::config::CONFIG;

pub struct Storage {
    pub app_dir: PathBuf,
    pub java_path: PathBuf,
    pub libraries_path: PathBuf,
    pub assets_path: PathBuf,
    pub clients: PathBuf,
}

impl Storage {
    pub fn default() -> Self {
        let app_dir = PathBuf::from(env::home_dir().unwrap()).join(&CONFIG.app_settings.home_dir);
        Self {
            app_dir: app_dir.clone(),
            java_path: app_dir.join("java"),
            libraries_path: app_dir.join("libraries"),
            assets_path: app_dir.join("assets"),
            clients: app_dir.join("clients"),
        }
    }

    pub fn init_dir() {
        fs::create_dir_all(Self::default().app_dir).unwrap();
    }
}
