use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::time::Duration;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TcpClientConfig{
    pub server_name: String,
    pub server_ip: String,
    pub server_port: String,
    pub server_timout: u64
}

#[derive(Debug, Clone)]
pub enum HeaderTypes{
    H4,
    H4Plus,
    Binary,
    BinaryPlus,
    None,
}