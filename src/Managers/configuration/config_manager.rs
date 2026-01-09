use std::{env, fs};
use std::path::PathBuf;
use serde_json::json;
use crate::Models::configurations::tcp_client_config;
use crate::Managers::data::json_manager;
use crate::Models::configurations::app_config::AppConfig;
use crate::Models::configurations::tcp_client_config::TcpClientConfig;

fn get_app_config_path() -> PathBuf {
    if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        return PathBuf::from(manifest_dir).join("app_config.json");
    }

    let exe_dir = env::current_exe()
        .expect("Failed to get executable path")
        .parent()
        .expect("Executable has no parent directory")
        .to_path_buf();

    exe_dir.join("app_config.json")
}

 pub fn get_tcp_config() -> tcp_client_config::TcpClientConfig {
     let config_path = get_app_config_path();
     let config_data = fs::read_to_string(&config_path).expect("Failed to read config file");
     let app_config: AppConfig = json_manager::to_object(&config_data).expect("Failed to deserialize config");
     let tcp_config_data = fs::read_to_string(&app_config.config_path).expect("Failed to read tcp client config file");
     let tcp_clietn_config: TcpClientConfig = json_manager::to_object(&tcp_config_data).expect("Failed to deserialize tcp client config");
     tcp_clietn_config
 }