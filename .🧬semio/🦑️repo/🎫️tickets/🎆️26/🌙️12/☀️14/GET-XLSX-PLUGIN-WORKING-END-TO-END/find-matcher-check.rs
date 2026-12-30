#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/matcher.rs"]
mod find;

fn main() {
    for (query, parts, match_case, whole, expected) in [
        ("needle", vec!["a nee", "dle here"], false, false, true),
        ("ÄPFEL", vec!["grüne ", "Äpfel"], false, false, true),
        ("ÄPFEL", vec!["Äpfel"], true, false, false),
        ("abc", vec!["xabc"], false, true, false),
        ("abc", vec!["A", "BC"], false, true, true),
        ("ababac", vec!["abababab", "ac"], true, false, true),
        ("İ", vec!["i", "̇"], false, true, true),
    ] {
        let pattern = find::Pattern::new(query, match_case, whole).unwrap();
        for grant in [1, 2, 7] {
            let mut cursor = find::Matcher::new(&pattern);
            for part in &parts {
                let mut offset = 0;
                while offset < part.len() || cursor.has_pending() { assert!(cursor.advance(part, &mut offset, grant).unwrap() > 0); }
            }
            assert_eq!(cursor.finish(), expected);
        }
    }
    let pattern = find::Pattern::new("needle", false, false).unwrap();
    let mut cursor = find::Matcher::new(&pattern);
    cursor.cancel();
    assert!(cursor.advance("needle", &mut 0, 1).is_err());
    let pattern = find::Pattern::new(&format!("{}b", "a".repeat(254)), true, false).unwrap();
    let text = format!("{}b", "a".repeat(100_000));
    let mut cursor = find::Matcher::new(&pattern);
    let mut offset = 0;
    while offset < text.len() || cursor.has_pending() { assert_eq!(cursor.advance(&text, &mut offset, 1).unwrap(), 1); }
    assert!(cursor.finish());
    println!("bounded matcher verified at three grants");
}
