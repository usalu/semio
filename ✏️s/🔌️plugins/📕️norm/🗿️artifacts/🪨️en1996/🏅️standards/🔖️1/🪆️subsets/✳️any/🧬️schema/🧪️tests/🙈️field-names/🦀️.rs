//! 🙈️ The internal field names a text must not show a reader. Shared by the tests of the report and the scene.

use std::collections::BTreeSet;

/// 🏷️ The compound field names of the snapshot schema, as stored and as the program spells them; a name that begins with a single letter, such as `f_yd_pa`, is a symbol in the second spelling.
pub fn internal_names() -> BTreeSet<String> {
    fn collect(value: &serde_json::Value, names: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Object(entries) => {
                for name in entries.get("properties").and_then(serde_json::Value::as_object).into_iter().flat_map(|fields| fields.keys()).filter(|name| name.contains(char::is_uppercase)) {
                    let spelled = name.chars().fold(String::new(), |out, letter| if letter.is_uppercase() { format!("{out}_{}", letter.to_lowercase()) } else { format!("{out}{letter}") });
                    names.extend([name.clone()].into_iter().chain((spelled.find('_') > Some(1)).then_some(spelled)));
                }
                entries.values().for_each(|inner| collect(inner, names));
            }
            serde_json::Value::Array(rows) => rows.iter().for_each(|row| collect(row, names)),
            _ => {}
        }
    }
    let mut names = BTreeSet::new();
    collect(&serde_json::from_str(include_str!("../../📸️snapshot/🔣️.json")).expect("snapshot schema"), &mut names);
    names
}

/// 🔎️ What `text` shows of the inside of the document: a document path, or one of `names` as a whole word.
pub fn internal_in(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').filter(|word| names.contains(*word));
    words.chain(["[id=", "[]"].into_iter().filter(|mark| text.contains(mark))).map(str::to_owned).collect()
}

#[test]
fn a_field_name_is_told_from_a_symbol_and_a_word() {
    let names = internal_names();
    assert!(names.len() > 100, "{}", names.len());
    for (text, found) in [("thicknessM must be 1", vec!["thicknessM"]), ("the slab_bearing_depth_m", vec!["slab_bearing_depth_m"]), ("walls[id=w].mu", vec!["[id="]), ("Thickness (wall-a) = 0, f_yd = 435 MPa, h_ef/t_ef, c_pe", vec![])] {
        assert_eq!(internal_in(text, &names), found, "{text}");
    }
}
