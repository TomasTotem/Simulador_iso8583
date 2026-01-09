use std::collections::HashMap;
use std::num::ParseIntError;
use anyhow::Result;

pub fn tlv_to_string(tlv_dictionary: HashMap<i32, String>) -> String{
    let mut tlv_message = String::new();
    for (key, value) in &tlv_dictionary{
        let tag = format!("{:02}", key);
        let length = format!("{:03}",value.len());
        tlv_message.push_str(&tag);
        tlv_message.push_str(&length);
        tlv_message.push_str(&value);
    }
    tlv_message
}

pub fn string_to_tlv(tlv_string: String) -> Result<HashMap<i32, String>>{
    let mut tlv_string = tlv_string;
    let mut dictionary: HashMap<i32,String> = HashMap::new();
    while tlv_string != String::from("") {
        let key_result = tlv_string[0..2].parse::<i32>();
        match key_result {
            Ok(key) => {
                let string_length= &tlv_string[2..5];
                let length: Result<usize, ParseIntError> = string_length.parse();
                match length {
                    Ok(length) => {
                        let total_length = length + 5;
                        if tlv_string.len() < total_length {
                            return Err(anyhow::anyhow!("Cant get value, string too short"));
                        }
                        let value = &tlv_string[5..total_length];
                        dictionary.insert(key, value.to_string());
                        tlv_string.drain(0..total_length);
                    },
                    Err(e) => {
                        let error_message = format!("Can't parse length to i32 - error: {}",e);
                        return Err(anyhow::anyhow!(error_message));
                    }
                }
            },
            Err(e) => {
                let error_message = format!("Can't parse key to i32 - error: {}",e);
                return Err(anyhow::anyhow!(error_message));
            }
        }
    };
    Ok(dictionary)
}

#[cfg(test)]
mod tests{
    use serde_json::to_string;
    use super::*;

    #[test]
    fn tst_tlv_to_string(){
        let mut test_hashmap: HashMap<i32,String> = HashMap::new();
        test_hashmap.insert(1,String::from("1a"));
        test_hashmap.insert(2,String::from("2b"));
        test_hashmap.insert(3,String::from("3c"));
        let result = tlv_to_string(test_hashmap);
        match result.as_str() {
            "010021a020022b030023c" => {

            },
            "010021a030023c020022b" => {

            },
            "020022b010021a030023c" => {

            },
            "020022b030023c010021a" => {

            },
            "030023c010021a020022b" => {

            },
            "030023c020022b010021a" => {

            },
            _ =>{
                panic!("Invalid tlv, the result was: {}", result);
            }
        }
    }

    #[test]
    fn tst_string_to_tlv(){
        let test_string = "010021a020022b030023c".to_string();
        let result = string_to_tlv(test_string);
        match result {
            Ok(test_hashmap) => {
                if(!test_hashmap.contains_key(&1)){
                    panic!("Cant get 1 value from hashmap");
                }
                if(!test_hashmap.contains_key(&2)){
                    panic!("Cant get 2 value from hashmap");
                }
                if(!test_hashmap.contains_key(&3)){
                    panic!("Cant get 3 value from hashmap");
                }
                let val1 = test_hashmap.get(&1).unwrap();
                let val2 = test_hashmap.get(&2).unwrap();
                let val3 = test_hashmap.get(&3).unwrap();
                if(val1 != "1a"){
                    panic!("Value 1 Invalid")
                }
                if(val2 != "2b"){
                    panic!("Value 2 Invalid")
                }
                if(val3 != "3c"){
                    panic!("Value 3 Invalid")
                }
            },
            Err(e) => {
                panic!("Cant get value to string - error: {}",e);
            }
        }
    }
}