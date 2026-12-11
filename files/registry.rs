//! Windows registry read helpers for Vmd.

pub const APP_KEY: &str = "Software\\Vmd\\Vmd";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmd";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmd") },
        RegValue { name: "Version",     value: String::from("v1.0.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmd") },
        RegValue { name: "Publisher",       value: String::from("Vmd") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmd\\uninstall.exe\"") },
    ]
}
