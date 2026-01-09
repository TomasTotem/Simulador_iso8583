mod Managers;
mod Models;

use std::fs;
use crate::Managers::configuration::config_manager;
use crate::Managers::Iso::Echo;
use crate::Managers::tcp::tcp_client_manager::send_message_and_get_response;

pub const APP_VERSION: &str = "V0.1.0";

#[tokio::main]
async fn main() {
   let tcp_config = config_manager::get_tcp_config();
   let message = Echo::create_echo_message();
   let response = send_message_and_get_response(&message, &tcp_config).await;
   match response {
      Ok(response) => {
         println!("response: {}", response);
      },
      Err(_) => {
         println!("Process failed");
      }
   }
}
