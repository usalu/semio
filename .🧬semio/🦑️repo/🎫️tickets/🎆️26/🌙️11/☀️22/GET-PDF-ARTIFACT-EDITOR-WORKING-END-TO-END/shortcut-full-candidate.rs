fn key(token: &str, german: bool) -> String {
    match (token, german) {
        ("shift", false) => "Shift".into(), ("shift", true) => "Umschalt".into(),
        ("pageup", false) => "Page Up".into(), ("pageup", true) => "Bild auf".into(),
        ("pagedown", false) => "Page Down".into(), ("pagedown", true) => "Bild ab".into(),
        ("escape", false) => "Escape".into(), ("escape", true) => "Escape".into(),
        ("delete", false) => "Delete".into(), ("delete", true) => "Entf".into(),
        ("backspace", false) => "Backspace".into(), ("backspace", true) => "Rücktaste".into(),
        ("enter", false) => "Enter".into(), ("enter", true) => "Eingabe".into(),
        ("arrowleft", false) => "Left arrow".into(), ("arrowleft", true) => "Pfeil links".into(),
        ("arrowright", false) => "Right arrow".into(), ("arrowright", true) => "Pfeil rechts".into(),
        ("arrowup", false) => "Up arrow".into(), ("arrowup", true) => "Pfeil oben".into(),
        ("arrowdown", false) => "Down arrow".into(), ("arrowdown", true) => "Pfeil unten".into(),
        _ => token.to_ascii_uppercase(),
    }
}
fn describe(keys: &str, german: bool) -> String {
    let mut alternatives = Vec::new();
    for chord in keys.split(',') {
        let parts: Vec<_> = chord.split('+').collect();
        let has_mod = parts.contains(&"mod");
        for apple in [false, true] {
            if apple && !has_mod { break; }
            let formatted = parts.iter().map(|part| if *part == "mod" { if apple { "Command".to_owned() } else if german { "Strg".to_owned() } else { "Control".to_owned() } } else { key(part, german) }).collect::<Vec<_>>().join(" + ");
            alternatives.push(if has_mod { format!("{} ({})", formatted, if apple { "Apple" } else { "Windows/Linux" }) } else { formatted });
        }
    }
    alternatives.join(if german { " oder " } else { " or " })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn alternatives_and_punctuation() {
        assert_eq!(describe("mod+=", false), "Control + = (Windows/Linux) or Command + = (Apple)");
        assert_eq!(describe("delete,backspace", true), "Entf oder Rücktaste");
        assert_eq!(describe("shift+arrowleft", true), "Umschalt + Pfeil links");
        assert_eq!(describe("mod+shift+]", false), "Control + Shift + ] (Windows/Linux) or Command + Shift + ] (Apple)");
    }
}
