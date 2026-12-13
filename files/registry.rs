//! Windows registry read helpers for Softube Fet Compressor Mkii.

pub const APP_KEY: &str = "Software\\Softube\\Softube Fet Compressor Mkii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Fet Compressor Mkii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Fet Compressor Mkii") },
        RegValue { name: "Version",     value: String::from("v3.5.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Fet Compressor Mkii") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Fet Compressor Mkii\\uninstall.exe\"") },
    ]
}
