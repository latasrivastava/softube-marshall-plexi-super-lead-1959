//! Windows registry read helpers for Softube Marshall Plexi Super Lead 1959.

pub const APP_KEY: &str = "Software\\Softube\\Softube Marshall Plexi Super Lead 1959";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Marshall Plexi Super Lead 1959";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Marshall Plexi Super Lead 1959") },
        RegValue { name: "Version",     value: String::from("v4.3.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Marshall Plexi Super Lead 1959") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Marshall Plexi Super Lead 1959\\uninstall.exe\"") },
    ]
}
