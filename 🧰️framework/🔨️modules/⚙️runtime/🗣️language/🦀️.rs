//! 🗣️ Expands named fields in an authored language message.

/// 🧬️ The authored runtime protocol for choosing a language.
pub const PROTOCOL: &str = include_str!("🔣️.json");

/// ✍️ Copies each supplied value literally and preserves unrecognized fields.
pub fn expand(template: &str, values: &[(&str, &str)]) -> String {
    let mut parts = template.split('{');
    let mut rendered = String::with_capacity(template.len());
    rendered.push_str(parts.next().unwrap_or_default());
    for part in parts {
        if let Some((name, tail)) = part.split_once('}') {
            if let Some((_, value)) = values.iter().find(|(key, _)| *key == name) {
                rendered.push_str(value);
                rendered.push_str(tail);
                continue;
            }
        }
        rendered.push('{');
        rendered.push_str(part);
    }
    rendered
}


/// 🌐️ Selects an offered host language from locale variables and operating-system preferences.
pub fn host_language<'a>(offered: &'a [&'a str], environment: &dyn Fn(&str) -> Option<String>, system: impl FnOnce() -> Vec<String>) -> Option<&'a str> {
    let select = |value: &str| {
        let tag = value.trim().split(['-', '_', '.', '@']).next().unwrap_or_default();
        offered.iter().copied().find(|language| tag.eq_ignore_ascii_case(language))
    };
    if let Some(value) = environment("LANGUAGE") {
        if let Some(language) = value.split(':').find_map(select) { return Some(language); }
    }
    if let Some(value) = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().filter_map(environment).find(|value| !value.is_empty()) {
        if let Some(language) = select(&value) { return Some(language); }
    }
    system().iter().find_map(|value| select(value))
}

/// 🖥️ Reads the operating system language list in preference order.
#[cfg(target_os = "macos")]
pub fn system_languages() -> Vec<String> {
    use std::ffi::{c_char, c_void, CStr};
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyPreferredLanguages() -> *const c_void;
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
        fn CFStringGetCString(string: *const c_void, buffer: *mut c_char, capacity: isize, encoding: u32) -> u8;
        fn CFRelease(value: *const c_void);
    }
    let mut languages = Vec::new();
    unsafe {
        let values = CFLocaleCopyPreferredLanguages();
        if !values.is_null() {
            for index in 0..CFArrayGetCount(values) {
                let mut buffer = [0; 128];
                if CFStringGetCString(CFArrayGetValueAtIndex(values, index), buffer.as_mut_ptr(), buffer.len() as isize, 0x0800_0100) != 0 {
                    if let Ok(value) = CStr::from_ptr(buffer.as_ptr()).to_str() {
                        languages.push(value.into());
                    }
                }
            }
            CFRelease(values);
        }
    }
    languages
}

#[cfg(windows)]
pub fn system_languages() -> Vec<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(buffer: *mut u16, capacity: i32) -> i32;
    }
    let mut buffer = [0; 85];
    let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 1 { return Vec::new(); }
    vec![String::from_utf16_lossy(&buffer[..length as usize - 1])]
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn system_languages() -> Vec<String> { Vec::new() }


#[cfg(test)]
mod tests {
    #[test]
    fn expansion_preserves_unknown_fields_and_literal_values() {
        let template = "Hallo {peer}, {unknown}";
        let fields = [("peer", "{literal}")];
        assert_eq!(super::expand(template, &fields), "Hallo {literal}, {unknown}");
    }
    #[test]
    fn host_language_follows_shared_protocol_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in fixture["resolve"].as_array().unwrap() {
            if !row["args"].as_array().unwrap().is_empty() || row["environment"].get("SEMIO_LANGUAGE").is_some() { continue; }
            let env = |name: &str| row["environment"].get(name).and_then(|v| v.as_str()).map(str::to_owned);
            let os: Vec<String> = row["os"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
            let expected = row["expected"]["language"].as_str();
            assert_eq!(super::host_language(&["en", "de"], &env, || os), expected, "{}", row["name"]);
        }
    }

    #[test]
    fn host_language_ignores_command_language() {
        let env = |name: &str| match name {
            "SEMIO_LANGUAGE" => Some("de".to_owned()),
            "LANG" => Some("en_US.UTF-8".to_owned()),
            _ => None,
        };
        assert_eq!(super::host_language(&["en", "de"], &env, Vec::new), Some("en"));
    }

}
