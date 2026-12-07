//! 🪟 Resolves the Windows bootstrap Node and declared program directory candidates.

use serde_json::Value;
use std::{path::PathBuf, sync::LazyLock};

static PINS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json")).expect("authored bootstrap pins"));

#[derive(Default)]
pub(crate) struct WindowsNodeLocations {
    local: Option<PathBuf>,
    programs: Vec<PathBuf>,
}

/// 📂 Normalizes a drive-rooted directory using ASCII separators in the original OS string encoding.
fn drive_directory(path: PathBuf) -> Option<PathBuf> {
    let bytes = path.as_os_str().as_encoded_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || !matches!(bytes[2], b'/' | b'\\') {
        return None;
    }
    let mut parts = Vec::new();
    for component in bytes[3..].split(|byte| matches!(byte, b'/' | b'\\')) {
        match component {
            b"" | b"." => {}
            b".." => { parts.pop(); }
            name => parts.push(name),
        }
    }
    let mut result = PathBuf::from(format!("{}:{}", char::from(bytes[0]), std::path::MAIN_SEPARATOR));
    for (index, name) in parts.into_iter().enumerate() {
        if index > 0 { result.as_mut_os_string().push(std::path::MAIN_SEPARATOR_STR); }
        result.as_mut_os_string().push(unsafe { std::ffi::OsStr::from_encoded_bytes_unchecked(name) });
    }
    Some(result)
}

impl WindowsNodeLocations {
    pub(crate) fn read(environment: impl Fn(&str) -> Option<PathBuf>) -> Self {
        let policy = &PINS["definitions"]["WindowsNodeInstallation"]["const"];
        let drive_root = |name: &str| environment(name).and_then(drive_directory);
        Self {
            local: drive_root(policy["environment"].as_str().expect("Node install environment")),
            programs: ["ProgramW6432", "ProgramFiles"].into_iter().filter_map(drive_root).collect(),
        }
    }

    pub(crate) fn bootstrap(&self, pin: &str) -> Option<PathBuf> {
        let mut path = self.local.clone()?;
        let policy = &PINS["definitions"]["WindowsNodeInstallation"]["const"];
        if pin.split('.').count() != 3 || !pin.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        for part in policy["directories"].as_array()? { path.push(part.as_str()?); }
        path.push(format!("{}{pin}", policy["versionPrefix"].as_str()?));
        Some(path.join(policy["executable"].as_str()?))
    }

    pub(crate) fn program_directories<'a>(&'a self, names: &'a Value) -> impl Iterator<Item = PathBuf> + 'a {
        self.programs.iter().flat_map(move |root| names.as_array().into_iter().flatten().filter_map(Value::as_str).map(|name| root.join(name)))
    }
}
