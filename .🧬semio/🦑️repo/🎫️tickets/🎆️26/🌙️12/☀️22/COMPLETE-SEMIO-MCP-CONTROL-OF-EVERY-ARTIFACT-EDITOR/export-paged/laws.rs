//! 📤️ A large export is never answered whole: its pages join to exactly its bytes, stay the bytes of that export, and are
//! read only by the session that made it. Language-neutral cases (hashes from Python `hashlib`): `🧫️fixtures/📤️export.json`.
use super::{base64_encode, paged_results, FILE_INLINE_BYTES, RESULT_RESOURCE_PREFIX};
use serde_json::{json, Value};

fn data(bytes: usize) -> Vec<u8> {
    (0..bytes).map(|index| ((index * 31 + 7) % 251) as u8).collect()
}

fn envelope() -> Value {
    json!({ "schema": "semio.mcp.untrusted-content/v1", "notice": "data", "provenance": { "source": "artifact-export" }, "content": null })
}

fn page(session: &str, resource: &str, number: u64) -> Value {
    let rest = resource.strip_prefix(RESULT_RESOURCE_PREFIX).expect("a result resource").replace("{page}", &number.to_string());
    serde_json::from_str(&paged_results().read(session, &rest).expect("page")).expect("a page is JSON")
}

#[test]
fn a_file_above_the_limit_is_never_answered_whole_and_its_pages_join_to_exactly_its_bytes() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/📤️export.json")).expect("cases");
    assert_eq!(fixture["inlineBytes"], FILE_INLINE_BYTES);
    for case in fixture["cases"].as_array().expect("rows") {
        let name = case["name"].as_str().expect("name");
        let session = format!("export-{name}");
        let bytes = data(case["bytes"].as_u64().expect("bytes") as usize);
        let whole = base64_encode(&bytes);
        let (sha256, answer) = paged_results().answer_file(&session, &bytes, envelope());
        assert_eq!(sha256, case["sha256"].as_str().expect("hash"), "{name}");
        assert_eq!(answer["provenance"]["source"], "artifact-export", "{name}: the wrapper stays");
        let first = answer["content"]["contentBase64"].as_str().expect("content").to_string();
        if case["inline"] == true {
            assert_eq!(first, whole, "{name}");
            assert!(answer["content"].get("pages").is_none(), "{name}");
            continue;
        }
        assert!(first.len() < whole.len(), "{name}: never whole");
        let pages = &answer["content"]["pages"];
        assert_eq!((pages["totalBytes"].as_u64(), pages["pageCount"].as_u64(), pages["pageBytes"].as_u64()), (Some(bytes.len() as u64), case["pages"].as_u64(), fixture["pageBytes"].as_u64()), "{name}");
        assert_eq!(pages["sha256"], sha256.as_str(), "{name}");
        let resource = pages["resource"].as_str().expect("resource").to_string();
        let mut joined = String::new();
        for number in 0..pages["pageCount"].as_u64().expect("count") {
            let part = page(&session, &resource, number);
            assert_eq!(part["provenance"]["source"], "artifact-export", "{name}: every page is wrapped");
            let text = part["content"]["contentBase64"].as_str().expect("page content");
            assert_eq!(text.len() % 4, 0, "{name}: page {number} decodes on its own");
            if number == 0 {
                assert_eq!(text, first, "{name}");
            }
            joined.push_str(text);
        }
        assert_eq!(joined, whole, "{name}");
        assert!(joined.ends_with(case["tail"].as_str().expect("tail")), "{name}");
    }
}

#[test]
fn a_page_stays_the_bytes_of_its_export_and_another_session_or_page_is_refused() {
    let session = "export-law";
    let before = data(FILE_INLINE_BYTES * 3);
    let mut after = before.clone();
    after[0] ^= 1;
    let (_, old) = paged_results().answer_file(session, &before, envelope());
    let resource = old["content"]["pages"]["resource"].as_str().expect("resource").to_string();
    let first = page(&session, &resource, 0);
    let (_, new) = paged_results().answer_file(session, &after, envelope());
    assert_ne!(new["content"]["pages"]["resource"], resource.as_str(), "an edited document is another export");
    assert_eq!(page(&session, &resource, 0), first, "the old pages are not mixed with the edit");
    let rest = resource.strip_prefix(RESULT_RESOURCE_PREFIX).expect("resource");
    let count = old["content"]["pages"]["pageCount"].as_u64().expect("count");
    for (reader, asked) in [("another-session", rest.replace("{page}", "0")), ("export-law", rest.replace("{page}", &count.to_string())), ("export-law", "file-0000/0".to_string())] {
        let refusal = paged_results().read(reader, &asked).expect_err("refused").message;
        assert!(refusal.contains("no paged result at") && refusal.contains("Kein seitenweises Ergebnis"), "{refusal}");
    }
}
