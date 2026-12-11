//! 🛡️ A type that declares `#[serde(...)]` container attributes must declare the same on `#[value(...)]`:
//! the first-party decoder reads only the latter, the JSON schema and the serde oracle read the former.
//! Decoder behaviour is proven against `serde_json`; the compile-time guard is proven on the expansion entry point.

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework_value_derive_expansion::{expand_from_value, expand_to_value};
use syn::{parse_quote, DeriveInput};

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
struct Strict {
    first_field: u32,
}

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum PerVariant {
    #[value(rename = "FIRST_ONE")]
    FirstOne,
}

fn object(entries: &[(&str, u32)]) -> DslValue {
    DslValue::Object(entries.iter().map(|(key, number)| ((*key).to_string(), DslValue::int(i64::from(*number)))).collect())
}

fn object_json(entries: &[(&str, u32)]) -> serde_json::Value {
    entries.iter().map(|(key, number)| ((*key).to_string(), serde_json::json!(number))).collect::<serde_json::Map<_, _>>().into()
}

#[test]
fn decoder_rejects_unknown_fields_exactly_like_serde() {
    for entries in [&[("firstField", 1)][..], &[("firstField", 1), ("extra", 2)][..], &[("extra", 2)][..]] {
        let ours = Strict::from_value(object(entries)).is_ok();
        let oracle = serde_json::from_value::<Strict>(object_json(entries)).is_ok();
        assert_eq!(ours, oracle, "{entries:?}");
    }
    assert!(Strict::from_value(object(&[("firstField", 1), ("extra", 2)])).is_err());
}

#[test]
fn unsupported_serde_case_is_spelled_per_variant() {
    assert_eq!(PerVariant::FirstOne.to_value(), DslValue::String("FIRST_ONE".into()));
    assert!(serde_json::from_value::<PerVariant>(serde_json::json!("FIRST_ONE")).is_ok());
}

fn rejection(input: DeriveInput) -> Vec<String> {
    [expand_from_value(&input), expand_to_value(&input)].into_iter().map(|result| result.expect_err("drift must fail to compile").to_string()).collect()
}

#[test]
fn serde_deny_without_value_deny_is_adopted_by_the_value_codec() {
    let input: DeriveInput = parse_quote! { #[serde(deny_unknown_fields)] struct Drift { a: u32 } };
    let declared: DeriveInput = parse_quote! { #[serde(deny_unknown_fields)] #[value(deny_unknown_fields)] struct Drift { a: u32 } };
    assert_eq!(expand_from_value(&input).expect("adopted").to_string(), expand_from_value(&declared).unwrap().to_string());
    assert!(expand_to_value(&input).is_ok());
}

#[test]
fn value_deny_without_serde_deny_fails_to_compile() {
    for message in rejection(parse_quote! { #[serde(rename_all = "camelCase")] #[value(rename_all = "camelCase", deny_unknown_fields)] struct Drift { a: u32 } }) {
        assert!(message.contains("deny_unknown_fields"), "{message}");
    }
}

#[test]
fn casing_tagging_and_default_drift_fail_to_compile() {
    let cases: [(DeriveInput, &str); 5] = [
        (parse_quote! { #[serde(rename_all = "lowercase")] enum Drift { A } }, "rename_all"),
        (parse_quote! { #[serde(tag = "kind")] enum Drift { A { b: u32 } } }, "tag"),
        (parse_quote! { #[serde(tag = "kind", content = "c")] #[value(tag = "kind")] enum Drift { A(u32) } }, "content"),
        (parse_quote! { #[value(default)] #[serde(rename_all = "camelCase")] struct Drift { a: u32 } }, "default"),
        (parse_quote! { #[serde(tag = "kind", rename_all_fields = "camelCase")] #[value(tag = "kind")] enum Drift { A { b: u32 } } }, "rename_all_fields"),
    ];
    for (input, key) in cases {
        for message in rejection(input) {
            assert!(message.contains(key), "{key}: {message}");
        }
    }
}

#[test]
fn agreeing_and_serde_free_types_compile() {
    let agreeing: DeriveInput = parse_quote! { #[serde(rename_all = "camelCase", deny_unknown_fields)] #[value(rename_all = "camelCase", deny_unknown_fields)] struct Fine { a_b: u32 } };
    let unsupported_case: DeriveInput = parse_quote! { #[serde(rename_all = "SCREAMING_SNAKE_CASE")] enum Fine { A } };
    let serde_free: DeriveInput = parse_quote! { #[value(deny_unknown_fields)] struct Fine { a: u32 } };
    for input in [agreeing, unsupported_case, serde_free] {
        assert!(expand_from_value(&input).is_ok());
        assert!(expand_to_value(&input).is_ok());
    }
}
