use super::*;

#[test]
fn a_follower_takes_only_a_clean_result() {
    let cases: Value = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    for case in cases["results"].as_array().unwrap() {
        let heard = case["lines"].as_array().unwrap().iter().filter_map(|line| published(line.as_str().unwrap())).last();
        assert_eq!(heard.filter(|result| result.shareable).map(|result| Value::from(result.exit)).unwrap_or_default(), case["followed"], "{}", case["name"]);
    }
}

#[test]
fn the_fingerprint_follows_the_sources_of_the_crate() {
    let cases: Value = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    for (at, case) in cases["material"].as_array().unwrap().iter().enumerate() {
        let root = std::env::temp_dir().join(format!("semio-join-{}-{at}", std::process::id()));
        std::fs::create_dir_all(root.join("m/target")).unwrap();
        std::fs::write(root.join("m/a.rs"), "a").unwrap();
        let arguments = ["--manifest-path".to_owned(), "m/Cargo.toml".to_owned()];
        let before = material(&root, "m/a.rs", &arguments, &|_| None);
        if let Some(changed) = case["change"].as_str() { std::fs::write(root.join(changed), "changed").unwrap(); }
        assert_eq!(material(&root, "m/a.rs", &arguments, &|_| None) == before, case["same"] == true, "{}", case["name"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
