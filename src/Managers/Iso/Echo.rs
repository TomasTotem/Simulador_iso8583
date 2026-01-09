pub fn create_echo_message() -> String {
    let message_type = "0804";
    let bitmap = "8030010000000000";
    let field_1 = "0000000C00000000";
    let field_11 = "10abvchsgetu";
    let field_12 = "12345678901234";
    let field_24 = "123";
    let field_93 = "041234";
    let field_94 = "06123456";
    format!("{message_type}{bitmap}{field_1}{field_11}{field_12}{field_24}{field_93}{field_94}")
}