//! 🧪 SpreadsheetML namespace fixtures check the public vocabulary.

use semio_s_artifact_stdio_xlsx_base_vocabulary::{expanded_attribute_name, workbook_namespaces};

/// 🧪️ Every case of the language-agnostic fixture resolves exactly as declared; `xmlns:*` declaration attributes are never refused as unbound prefixes.
/// @see ../🧫️fixtures/🔣️.json
#[test]
fn attribute_names_resolve_as_the_fixture_declares() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture is JSON");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let scope: Vec<(String, String)> = case["scope"].as_array().expect("scope").iter().map(|pair| (pair[0].as_str().expect("prefix").to_string(), pair[1].as_str().expect("uri").to_string())).collect();
        let resolved = expanded_attribute_name(case["attribute"].as_str().expect("attribute"), &scope);
        match case["expected"].as_object() {
            Some(expected) => assert_eq!(resolved, Ok((expected["namespace"].as_str().expect("namespace").to_string(), expected["local"].as_str().expect("local").to_string())), "{}", case["name"]),
            None => assert!(resolved.is_err(), "{}", case["name"]),
        }
    }
}
/// 🧪️ Every workbook of the fixture binds its relationship-id prefix wherever it declares it: on the root, on a descendant only, under another prefix, or not at all.
/// @see ../🧫️fixtures/🔣️.json
#[test]
fn workbook_namespaces_resolve_as_the_fixture_declares() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture is JSON");
    let cases = fixture["workbooks"].as_array().expect("workbooks");
    assert!(cases.iter().any(|case| case["name"].as_str().is_some_and(|name| name.contains("only on a child"))));
    for case in cases {
        let document = xml_document_from_text(case["xml"].as_str().expect("xml")).expect("fixture xml parses");
        let resolved = workbook_namespaces(document.root.as_ref().expect("root"));
        match case["expected"].as_object() {
            Some(expected) => {
                let resolved = resolved.unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
                assert_eq!(resolved.main, expected["main"].as_str().expect("main"), "{}", case["name"]);
                let ids: Vec<&str> = expected["relationshipIds"].as_array().expect("ids").iter().map(|id| id.as_str().expect("uri")).collect();
                assert_eq!(resolved.relationship_ids, ids, "{}", case["name"]);
            }
            None => assert!(resolved.is_err(), "{}", case["name"]),
        }
    }
}

#[test]
fn worksheet_protection_matches_fixture() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base_vocabulary::worksheet_cells_protected;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../worksheet-protection.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let document = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
        let result = worksheet_cells_protected(document.root.as_ref().unwrap());
        match case["expected"].as_bool() { Some(expected) => assert_eq!(result, Ok(expected), "{}", case["id"]), None => assert!(result.is_err(), "{}", case["id"]) }
    }
}
