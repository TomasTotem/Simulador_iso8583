// use crate::Models::configurations::db_config::DBConfig;
use crate::Models::configurations::main_config::MainConfig;
use crate::Models::configurations::tcp_client_config::TcpClientConfig;
// use crate::models::configurations::api_client_config::ApiClientConfig;
// use crate::models::configurations::api_controller_config::ApiControllerConfig;
use crate::Models::configurations::tcp_listener_config::TcpListenerConfig;
// use crate::Models::configurations::totem_log_config::TotemLogConfig;

#[derive(Debug)]
pub struct AllConfigs{
    pub main_config: MainConfig,
    // pub db_config: DBConfig,
    // pub totem_log_config: TotemLogConfig,
    pub license_tcp_client_config: TcpClientConfig,
    // pub api_client_config: ApiClientConfig,
    // pub api_controller_config: ApiControllerConfig,
    pub tcp_listener_config: TcpListenerConfig,
}