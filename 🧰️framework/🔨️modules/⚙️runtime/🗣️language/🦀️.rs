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

const FINDINGS_LIMIT: usize = 64;
const SHOWN_VALUE_UNITS: usize = 120;

static FINDINGS: std::sync::Mutex<std::collections::VecDeque<(&'static str, String)>> = std::sync::Mutex::new(std::collections::VecDeque::new());

/// 🏳️ The neutral line of a text that cannot be rendered: the key, then the values sorted by name, in no language so that nothing authored is guessed. The twin of `fallbackTextV1`.
/// @see 🧪️tests/🔣️.json `fallback`
pub fn fallback(key: &str, values: &[(&str, &str)]) -> String {
    let mut sorted: Vec<&(&str, &str)> = values.iter().collect();
    sorted.sort_by(|left, right| left.0.cmp(right.0));
    if sorted.is_empty() { return key.to_owned(); }
    let shown: Vec<String> = sorted.iter().map(|(name, value)| format!("{name}={}", value.chars().take(SHOWN_VALUE_UNITS).collect::<String>())).collect();
    format!("{key} {{{}}}", shown.join(", "))
}

/// 🚩️ Reports one text that could not be rendered as authored; the oldest of 64 findings is dropped and a service never fails from it.
pub fn report(reason: &'static str, key: &str) {
    let mut rows = FINDINGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    rows.push_back((reason, key.to_owned()));
    while rows.len() > FINDINGS_LIMIT { rows.pop_front(); }
}

/// 📋️ The findings of this process so far as `(reason, key)`, oldest first.
pub fn findings() -> Vec<(&'static str, String)> {
    FINDINGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).iter().cloned().collect()
}

/// 🧱️ Renders one leaf of a message table: the template expanded with the values, or, when the key has no template, the neutral line with a reported `unknown-key` finding; a placeholder without a value stays visible as `{name}` and reports `missing-placeholder`. It never fails, so a new value of a closed set never takes a service down. The twin of `renderMessageV1`.
/// @see 🧪️tests/🔣️.json `render`
pub fn render(template: Option<&str>, key: &str, values: &[(&str, &str)]) -> String {
    match template {
        Some(template) => {
            let unfilled = template.split('{').skip(1).filter_map(|part| part.split_once('}')).any(|(name, _)| !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '_') && !values.iter().any(|(given, _)| *given == name));
            if unfilled { report("missing-placeholder", key); }
            expand(template, values)
        }
        None => { report("unknown-key", key); fallback(key, values) }
    }
}

/// ✂️ Cuts `text` to at most `maximum` characters, never inside one: the middle gives way to `…`, so both ends of a path or a reason stay readable. The twin of `clippedTextV1`.
pub fn clipped(text: &str, maximum: usize) -> String {
    let length = text.chars().count();
    if length <= maximum { return text.to_owned(); }
    let kept = maximum.saturating_sub(1);
    let tail = kept / 2;
    text.chars().take(kept - tail).chain((maximum > 0).then_some('…')).chain(text.chars().skip(length - tail)).collect()
}

/// 📏️ Renders like [`render`] in at most `maximum` characters: every value longer than the largest common share that fits is [`clipped`] to it, so the authored sentence stays whole; a template that is too long on its own is clipped itself. The twin of `renderBoundedMessageV1`.
/// @see 🧪️tests/🔣️.json `bounded`
pub fn render_bounded(template: Option<&str>, key: &str, values: &[(&str, &str)], maximum: usize) -> String {
    let full = render(template, key, values);
    if full.chars().count() <= maximum { return full; }
    let Some(template) = template else { return clipped(&full, maximum) };
    let shared = |share: usize| {
        let owned: Vec<(&str, String)> = values.iter().map(|(name, value)| (*name, clipped(value, share))).collect();
        expand(template, &owned.iter().map(|(name, value)| (*name, value.as_str())).collect::<Vec<_>>())
    };
    let (mut fits, mut over) = (0, values.iter().map(|(_, value)| value.chars().count()).max().unwrap_or(0));
    while over > fits + 1 {
        let middle = fits + (over - fits) / 2;
        if shared(middle).chars().count() <= maximum { fits = middle } else { over = middle }
    }
    clipped(&shared(fits), maximum)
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
    fn fallback_and_render_follow_shared_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in fixture["fallback"].as_array().unwrap() {
            let owned: Vec<(String, String)> = row["values"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned())).collect();
            let values: Vec<(&str, &str)> = owned.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
            assert_eq!(super::fallback(row["key"].as_str().unwrap(), &values), row["expected"].as_str().unwrap(), "{}", row["name"]);
        }
        for row in fixture["render"].as_array().unwrap() {
            let owned: Vec<(String, String)> = row["values"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned())).collect();
            let values: Vec<(&str, &str)> = owned.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
            let key = row["key"].as_str().unwrap();
            let count = || super::findings().iter().filter(|(_, found)| found == key).count();
            let before = count();
            assert_eq!(super::render(row["template"].as_str(), row["key"].as_str().unwrap(), &values), row["expected"].as_str().unwrap(), "{}", row["name"]);
            assert_eq!(count() > before, row["finding"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn bounded_texts_follow_shared_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in fixture["bounded"].as_array().unwrap() {
            let owned: Vec<(String, String)> = row["values"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), value.as_str().unwrap().to_owned())).collect();
            let values: Vec<(&str, &str)> = owned.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
            let maximum = row["maximum"].as_u64().unwrap() as usize;
            let made = super::render_bounded(row["template"].as_str(), "bounded.vector", &values, maximum);
            assert_eq!(made, row["expected"].as_str().unwrap(), "{}", row["name"]);
            assert!(made.chars().count() <= maximum, "{}", row["name"]);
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
