#[test]
fn every_comment_vector_is_answered() {
    every("comment", |rule, case| match rule { Rule::Comment(rule) => Some(rule.check(text(case, "path"), text(case, "content"))), _ => None });
}

/// 🤝️ The path-emoji cases the Go and TypeScript implementations answer, limited to those that declare no reservation by hand.
#[test]
fn every_shared_path_emoji_case_without_declared_reservations_is_answered() {
    let shared: Value = serde_json::from_str(include_str!("../../../📚️library/🧪️tests/🧫️fixtures/🔏️path-emoji-statutes/🔣️.json")).unwrap();
    let document = json!({ "pathEmojiPolicy": { "genericEmojiIdentities": shared["genericEmojiIdentities"], "reservedSubtreeDirectoryNames": [] }, "fixedFilenameContracts": {}, "fixedDirectoryContracts": {}, "pathExclusions": {} });
    let taxonomy = NameTaxonomy::parse(&document.to_string()).unwrap();
    let rule = rules().rules.iter().find_map(|rule| match rule { Rule::PathName(rule) => Some(rule), _ => None }).unwrap();
    for case in shared["cases"].as_array().unwrap() {
        let entries = case["entries"].as_array().unwrap();
        if entries.iter().any(|entry| entry["reserved"].as_bool() == Some(true) || text(entry, "path").split('/').any(|part| part.starts_with('.'))) { continue; }
        let mut folders: std::collections::BTreeMap<&str, Vec<NameEntry<'_>>> = Default::default();
        for entry in entries {
            let (folder, name) = text(entry, "path").rsplit_once('/').unwrap_or(("", text(entry, "path")));
            folders.entry(folder).or_default().push(NameEntry { name, directory: text(entry, "nodeKind") == "directory" });
        }
        let mut observed: Vec<String> = folders.iter().flat_map(|(folder, entries)| rule.check(&taxonomy, &mut PathMatcher::default(), folder, entries, &|_| false)).map(|finding| {
            let key = rule.findings.iter().find(|(_, statutes)| statutes.values().any(|statute| *statute == finding.statute)).map(|(key, _)| key.as_str()).unwrap();
            let key = if key == "reserved" { "reserved-emoji" } else { key };
            format!("{key} {} {} {}", finding.path, finding.sibling, finding.emoji)
        }).collect();
        let mut expected: Vec<String> = case["expected"].as_array().unwrap().iter().map(|finding| format!("{} {} {} {}", text(finding, "kind"), text(finding, "path"), finding["sibling"].as_str().unwrap_or_default(), finding["emoji"].as_str().unwrap_or_default())).collect();
        observed.sort();
        expected.sort();
        assert_eq!(observed, expected, "{}", text(case, "id"));
    }
}

