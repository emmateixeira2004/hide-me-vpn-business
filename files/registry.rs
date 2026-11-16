//! Windows registry read helpers for Hide Me Vpn Business.

pub const APP_KEY: &str = "Software\\Hide\\Hide Me Vpn Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hide Me Vpn Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hide Me Vpn Business") },
        RegValue { name: "Version",     value: String::from("v4.5.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hide Me Vpn Business") },
        RegValue { name: "Publisher",       value: String::from("Hide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hide Me Vpn Business\\uninstall.exe\"") },
    ]
}
