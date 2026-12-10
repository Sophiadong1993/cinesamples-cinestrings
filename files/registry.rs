//! Windows registry read helpers for Cinesamples Cinestrings.

pub const APP_KEY: &str = "Software\\Cinesamples\\Cinesamples Cinestrings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cinesamples Cinestrings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cinesamples Cinestrings") },
        RegValue { name: "Version",     value: String::from("v1.9.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cinesamples Cinestrings") },
        RegValue { name: "Publisher",       value: String::from("Cinesamples") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cinesamples Cinestrings\\uninstall.exe\"") },
    ]
}
