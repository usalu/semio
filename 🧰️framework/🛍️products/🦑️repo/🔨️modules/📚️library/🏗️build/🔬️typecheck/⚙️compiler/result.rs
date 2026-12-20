//! 🗂️ Separates verified program files from the original compiler diagnostics.

pub(super) fn split_program(output: &str, mut is_file: impl FnMut(&str) -> bool) -> (String, String) {
    let (mut files, mut diagnostics) = (String::new(), String::new());
    let mut diagnostic_seen = false;
    let mut lines = output.split('\n').peekable();
    while let Some(line) = lines.next() {
        let line = if lines.peek().is_some() { line.strip_suffix('\r').unwrap_or(line) } else { line };
        if is_file(line) {
            if !files.is_empty() { files.push('\n'); }
            files.push_str(line);
        } else {
            if diagnostic_seen { diagnostics.push('\n'); }
            diagnostic_seen = true;
            diagnostics.push_str(line);
        }
    }
    (files, diagnostics)
}

#[cfg(test)]
#[test]
fn the_compiler_projection_matches_the_neutral_vectors() {
    let data: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/result.json")).unwrap();
    let paths = |value: &serde_json::Value| value.as_array().unwrap().iter()
        .map(|name| name.as_str().unwrap().replace("{root}", "/fixture")).collect::<Vec<_>>();
    let existing = paths(&data["existing"]);
    for row in data["cases"].as_array().unwrap() {
        let body = row["body"].as_str().unwrap().replace("{root}", "/fixture");
        let (files, diagnostics) = split_program(&body, |line| existing.iter().any(|entry| entry == line));
        assert_eq!(files, paths(&row["files"]).join("\n"));
        assert_eq!(diagnostics, row["diagnostics"].as_str().unwrap().replace("{root}", "/fixture"));
        assert!(files.len() + diagnostics.len() <= body.len());
    }
}
