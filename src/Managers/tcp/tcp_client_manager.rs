use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::Mutex,
};
use anyhow::Result;
use core::time::Duration;
use crate::Models::configurations::tcp_client_config::TcpClientConfig;

pub async fn send_message_and_get_response(message: &String, client_config: &TcpClientConfig) -> Result<String>{

    let message_length = message.len();
    let message_with_header = format!("{:04}{message}", message_length);
    let complete_message = message_with_header.as_bytes().to_vec();
    let complete_server_add = format!("{}:{}", client_config.server_ip, client_config.server_port);
    println!("complete message, {}", &message_with_header);
    let stream = tokio::time::timeout(Duration::from_secs(client_config.server_timout), TcpStream::connect(&complete_server_add)).await;
    if stream.is_err() {
        return Err(anyhow::anyhow!("Connection timed out"));
    };
    let stream = stream?;
    if stream.is_err(){
        return Err(anyhow::anyhow!("Connection failed"));
    };
    let mut stream = stream?;
    stream.write_all(&complete_message).await?;
    let mut buffer = vec![0; 1024];
    let bytes_read = tokio::time::timeout(Duration::from_secs(client_config.server_timout), stream.read(&mut buffer) ).await;
    if bytes_read.is_err(){
        return Err(anyhow::anyhow!("Buffer timed out"));
    };
    let bytes_read = bytes_read?;
    if bytes_read.is_err(){
        return Err(anyhow::anyhow!("Failed to read buffer"));
    };
    let bytes_read = bytes_read?;
    buffer.truncate(bytes_read);
    Ok(String::from_utf8(buffer)?)
}