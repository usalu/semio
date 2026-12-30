//! 🗣️ Language choice, refusal and subtags over the shared language protocol vectors.
use super::*;

const PROTOCOL: &str = include_str!("../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🔣️.json");
const VECTORS: &str = include_str!("../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json");

fn load(source: &str) -> Value { serde_json::from_str(source).unwrap() }

#[test]
fn every_shared_row_resolves_with_its_source_or_is_refused_with_its_kind() {
    let (protocol, vectors) = (load(PROTOCOL), load(VECTORS));
    let offered = vectors["languages"].as_array().unwrap();
    for row in vectors["resolve"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let words = |key: &str| row[key].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let env = |variable: &str| row["environment"][variable].as_str().map(str::to_owned);
        let chosen = choose_language(&protocol, offered, &words("args"), &env, || words("os"));
        let Some(kind) = row["refusal"].as_str() else {
            let chosen = chosen.unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
            assert_eq!((Some(chosen.language), Some(chosen.source.as_str())),
                (row["expected"]["language"].as_str(), row["expected"]["source"].as_str()), "{name}");
            continue;
        };
        let refusal = chosen.err().unwrap_or_else(|| panic!("{name}: not refused"));
        assert_eq!(refusal.kind.key(), kind, "{name}");
        let causes = match kind {
            "none" => ["--language=en|de", "--language=en|de"],
            "flag" => ["Unknown language", "Unbekannte Sprache"],
            _ => ["SEMIO_LANGUAGE names a language that is not offered", "SEMIO_LANGUAGE nennt eine nicht angebotene Sprache"],
        };
        let lines: Vec<_> = refusal.message.lines().collect();
        assert_eq!(lines.len(), offered.len(), "{name}");
        for (line, cause) in lines.iter().zip(causes) { assert!(line.contains(cause), "{name}: {line}"); }
        let subject = match kind {
            "flag" => "--language",
            "variable" => "SEMIO_LANGUAGE",
            _ => "",
        };
        assert_eq!(refusal.name, subject, "{name}");
    }
}

#[test]
fn every_shared_locale_reduces_to_its_subtag_and_neutral_values_to_none() {
    let (protocol, vectors) = (load(PROTOCOL), load(VECTORS));
    for row in vectors["tags"].as_array().unwrap() {
        assert_eq!(language_subtag(&protocol, row[0].as_str().unwrap()).as_deref(), row[1].as_str(), "{row}");
    }
    for value in vectors["neutral"].as_array().unwrap() {
        assert_eq!(language_subtag(&protocol, value.as_str().unwrap()), None, "{value}");
    }
}
