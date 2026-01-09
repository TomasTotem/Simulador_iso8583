use serde::de::DeserializeOwned;
use serde::Serialize;

pub fn to_object<T>(input_string: &str) -> Result<T, serde_json::Error>
where
    T: DeserializeOwned,
{
    serde_json::from_str(input_string)
}

pub fn to_json_str<T>(value: &T) -> Result<String, serde_json::Error>
where
    T: Serialize,
{
    serde_json::to_string(value)
}

#[cfg(test)]
mod tests{
    use serde::Deserialize;
    use serde_json::to_string;
    use super::*;

    #[derive(Debug, Deserialize, Serialize)]
    pub struct TestObject{
        pub controller_port: u16,
        pub log_path: String,
        pub logs_enabled: bool,
    }

    #[test]
    fn tst_to_json_str(){
        let test_object = TestObject{
            controller_port: 7777,
            log_path: "C:\\Test".to_string(),
            logs_enabled: true,
        };
        let result = to_json_str(&test_object);
        let result = match result {
            Ok(result) => {
                result
            },
            Err(e) => {
                panic!("Error converting test object to json: {:?}", e);
            }
        };
        if result !=  "{\"controller_port\":7777,\"log_path\":\"C:\\\\Test\",\"logs_enabled\":true}" {
            panic!("Test object did not convert successfully, the result was: {:?}", result);
        }
    }
    #[test]
    fn tst_to_object(){
        let test_object = "{\"controller_port\":7777,\"log_path\":\"C:\\\\Test\",\"logs_enabled\":true}".to_string();
        let result: Result<TestObject, serde_json::Error> = to_object(&test_object);
        let result = match result {
            Ok(result) => {
                result
            },
            Err(e) => {
                panic!("Error converting test object to json: {:?}", e);
            }
        };
        let other_object = TestObject{
            controller_port: 7777,
            log_path: "C:\\Test".to_string(),
            logs_enabled: true,
        };
        if result.controller_port != other_object.controller_port || result.log_path != other_object.log_path || result.logs_enabled != other_object.logs_enabled {
            panic!("Test object did not convert successfully, the result was: {:?}", result);
        }
    }
}