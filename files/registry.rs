//! Windows registry read helpers for Minitab 22.

pub const APP_KEY: &str = "Software\\Minitab\\Minitab 22";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Minitab 22";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Minitab 22") },
        RegValue { name: "Version",     value: String::from("v2.1.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Minitab 22") },
        RegValue { name: "Publisher",       value: String::from("Minitab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Minitab 22\\uninstall.exe\"") },
    ]
}
