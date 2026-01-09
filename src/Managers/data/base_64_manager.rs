use base64::{prelude::BASE64_STANDARD, Engine};
use anyhow::Result;

pub fn url_encode_bytes_to_string(item_to_convert: &[u8]) -> String{
    let base_64_string = BASE64_STANDARD.encode(item_to_convert);
    let url_safe_string = base_64_string.trim_end_matches('=');
    let url_safe_string = url_safe_string.replace("+", "-");
    let url_safe_string= url_safe_string.replace("/", "_");
    url_safe_string
}

pub fn url_encode_string_to_string(item_to_convert: &str) -> String{
    url_encode_bytes_to_string(item_to_convert.as_bytes())
}

pub fn url_decode_string_to_bytes(url_safe_string: &str) -> Result<Vec<u8>>{
    let url_safe_string= url_safe_string.replace("-", "+");
    let mut url_safe_string= url_safe_string.replace("_", "/");
    if (url_safe_string.len()%4)!=0 && (url_safe_string.len()%4)!=1{
        if (url_safe_string.len()%4) == 2{
            url_safe_string.push_str("==");
        } else if (url_safe_string.len()%4) == 3 {
            url_safe_string.push_str("=");
        }
    }
    let decoded_message = BASE64_STANDARD.decode(url_safe_string);
    match decoded_message {
        Ok(decoded_message) => {
            Ok(decoded_message)
        },
        Err(_) =>{
            Err(anyhow::anyhow!("Invalid base64 message"))
        }
    }
}

pub fn url_decode_string_to_string(item_to_convert: &str) -> Result<String>{
    let bytes = url_decode_string_to_bytes(item_to_convert);
    match bytes {
        Ok(bytes) => {
            let message = String::from_utf8(bytes);
            match message {
                Ok(message) => {
                    Ok(message)
                },
                Err(_) => {
                    Err(anyhow::anyhow!("Invalid utf8 codification"))
                }
            }
        },
        Err(e) => {
            Err(e)
        }
    }
}

pub fn normal_encode_bytes_to_string(item_to_convert: &[u8]) -> String{
    let base_64_string = BASE64_STANDARD.encode(item_to_convert);
    base_64_string
}

pub fn normal_decode_string_to_bytes(url_safe_string: &str) -> Result<Vec<u8>>{

    let decoded_message = BASE64_STANDARD.decode(url_safe_string);
    match decoded_message {
        Ok(decoded_message) => {
            Ok(decoded_message)
        },
        Err(_) =>{
            Err(anyhow::anyhow!("Invalid base64 message"))
        }
    }
}


