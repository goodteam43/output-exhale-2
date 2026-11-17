//! Windows registry read helpers for Output Exhale 2.

pub const APP_KEY: &str = "Software\\Output\\Output Exhale 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Output Exhale 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Output Exhale 2") },
        RegValue { name: "Version",     value: String::from("v2.2.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Output Exhale 2") },
        RegValue { name: "Publisher",       value: String::from("Output") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Output Exhale 2\\uninstall.exe\"") },
    ]
}
