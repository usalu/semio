//! 🔬️ Incremental byte-exact catalog lookup vectors.
use super::{puzzle5d_compare_catalog_page, Puzzle5dCatalogMatch};

#[test]
fn paged_lookup_matches_language_neutral_vectors() {
    let input: serde_json::Value = serde_json::from_str(include_str!("🔣️catalog-index.json")).unwrap();
    for case in input["cases"].as_array().unwrap() {
        let desired = case["wanted"].as_str().unwrap();
        let page = case["page"].as_u64().unwrap() as usize;
        let rows = case["rows"].as_array().unwrap();
        let mut found = None;
        for (index, row) in rows.iter().enumerate() {
            let mut offset = 0;
            loop {
                match puzzle5d_compare_catalog_page(row.as_str().unwrap(), desired, offset, page) {
                    Puzzle5dCatalogMatch::Different => break,
                    Puzzle5dCatalogMatch::Continue(next) => { assert!(next > offset); assert!(next - offset <= page); offset = next; },
                    Puzzle5dCatalogMatch::Equal => { found = Some(index); break; },
                }
            }
            if found.is_some() { break; }
        }
        assert_eq!(found, case["expected"].as_u64().map(|value| value as usize), "{}", case["id"]);
    }
}
