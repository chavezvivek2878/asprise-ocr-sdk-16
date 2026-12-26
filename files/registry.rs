//! Windows registry read helpers for Asprise Ocr Sdk 16.

pub const APP_KEY: &str = "Software\\Asprise\\Asprise Ocr Sdk 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Asprise Ocr Sdk 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Asprise Ocr Sdk 16") },
        RegValue { name: "Version",     value: String::from("v2.6.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Asprise Ocr Sdk 16") },
        RegValue { name: "Publisher",       value: String::from("Asprise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Asprise Ocr Sdk 16\\uninstall.exe\"") },
    ]
}
