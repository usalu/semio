//! 🌱️ A container `#[value(default)]` fills every missing field from the struct's own `Default`, exactly as serde's container default does, in the plain and the controlled decoder. An explicit field default still wins over the container.
//! @see https://serde.rs/container-attrs.html#default

use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::{DslValue, FromValue as _, NativeDecodeControl};
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive_expansion::expand_from_value;
use syn::parse_quote;

#[derive(Debug, Clone, Default, PartialEq, FromValue, serde::Deserialize)]
enum Mode {
    #[default]
    Off,
    On,
}

#[derive(Debug, Clone, PartialEq, FromValue, serde::Deserialize)]
#[value(default)]
#[serde(default)]
struct Camera { x: f64, zoom: f64 }
impl Default for Camera {
    fn default() -> Self { Self { x: 0.0, zoom: 1.0 } }
}

fn path_default() -> u32 { 77 }

#[derive(Debug, Clone, PartialEq, FromValue, serde::Deserialize)]
#[value(default)]
#[serde(default)]
struct Authored {
    enabled: bool,
    azimuth: f64,
    color: String,
    position: [f64; 3],
    tags: Vec<String>,
    label: Option<String>,
    camera: Camera,
    limit: u32,
    mode: Mode,
    #[value(default)]
    #[serde(default)]
    plain: u32,
    #[value(default = "path_default")]
    #[serde(default = "path_default")]
    path: u32,
}
impl Default for Authored {
    fn default() -> Self {
        Self { enabled: true, azimuth: 45.0, color: "#ffffff".into(), position: [3.0, -3.0, 2.0], tags: vec!["main".into()], label: Some("sun".into()), camera: Camera { x: 9.0, zoom: 0.75 }, limit: 100, mode: Mode::On, plain: 5, path: 6 }
    }
}

#[derive(Debug, Clone, Default, PartialEq, FromValue, serde::Deserialize)]
#[value(default)]
#[serde(default)]
struct Derived { count: u32, name: String, rows: Vec<u32>, mode: Mode, camera: Camera }

#[derive(Debug, Clone, PartialEq, FromValue, serde::Deserialize)]
#[value(default)]
#[serde(default)]
struct Generic<T> { rows: Vec<T>, page: u32 }
impl<T> Default for Generic<T> {
    fn default() -> Self { Self { rows: Vec::new(), page: 50 } }
}

#[derive(Debug, Clone, PartialEq, FromValue, serde::Deserialize)]
struct Required { id: String }

#[derive(Debug, Clone, PartialEq, FromValue, serde::Deserialize)]
#[value(default)]
#[serde(default)]
struct Skipped {
    #[value(skip)]
    #[serde(skip)]
    revision: u32,
    count: u32,
}
impl Default for Skipped {
    fn default() -> Self { Self { revision: 12, count: 34 } }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🌱️container-default/🔣️.json")).expect("container default fixture")
}

fn controlled<T: semio_framework_value::FromValue>(input: &serde_json::Value, maximum: usize) -> (Result<T, semio_framework_value::ValueError>, usize) {
    let mut callback = |_| true;
    let mut control = NativeDecodeControl::new(maximum, &mut callback);
    let decoded = T::from_value_controlled(&DslValue::from(input), &mut control);
    (decoded, control.owned_bytes())
}

fn agree<T: semio_framework_value::FromValue + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(id: &str, input: &serde_json::Value) {
    let oracle = serde_json::from_value::<T>(input.clone()).ok();
    assert_eq!(T::from_value(DslValue::from(input)).ok(), oracle, "plain {id}");
    assert_eq!(controlled::<T>(input, 1 << 20).0.ok(), oracle, "controlled {id}");
}

#[test]
fn missing_fields_agree_with_the_serde_container_default() {
    for row in fixture()["rows"].as_array().expect("rows") {
        let (id, input) = (row["id"].as_str().expect("id"), &row["json"]);
        match row["type"].as_str().expect("type") {
            "authored" => agree::<Authored>(id, input),
            "derived" => agree::<Derived>(id, input),
            "generic" => agree::<Generic<u32>>(id, input),
            "required" => agree::<Required>(id, input),
            other => panic!("unknown fixture type {other}"),
        }
    }
}

#[test]
fn skipped_fields_take_the_container_default_like_serde() {
    let input = serde_json::json!({});
    assert_eq!(Skipped::from_value(DslValue::from(&input)).expect("plain"), serde_json::from_value::<Skipped>(input).expect("oracle"));
}

#[test]
fn a_complete_value_never_builds_the_container_default() {
    #[derive(Debug, FromValue)]
    #[value(default)]
    struct Guarded { count: u32 }
    impl Default for Guarded {
        fn default() -> Self { panic!("container default built without a missing field") }
    }
    let input = serde_json::json!({ "count": 3 });
    assert_eq!(Guarded::from_value(DslValue::from(&input)).expect("plain").count, 3);
    assert_eq!(controlled::<Guarded>(&input, 1 << 20).0.expect("controlled").count, 3);
}

#[test]
fn controlled_defaults_charge_their_heap_and_respect_the_budget() {
    let fixture = fixture();
    let complete = &fixture["rows"].as_array().expect("rows").iter().find(|row| row["id"] == "complete").expect("complete row")["json"];
    let without = |key: &str| {
        let mut entries = complete.as_object().expect("object").clone();
        entries.remove(key);
        controlled::<Authored>(&entries.into(), 1 << 20)
    };
    let (_, whole) = controlled::<Authored>(complete, 1 << 20);
    let text = fixture["budget"]["missingTextBytes"].as_u64().expect("text bytes") as usize;
    let (decoded, owned) = without("color");
    assert_eq!(decoded.expect("text default").color, "#ffffff");
    assert_eq!(owned, whole - "red".len() + text);
    let (decoded, owned) = without("tags");
    assert_eq!(decoded.expect("list default").tags, ["main"]);
    assert_eq!(owned, whole - "a".len() + fixture["budget"]["missingTagBytes"].as_u64().expect("tag bytes") as usize);
    assert!(controlled::<Authored>(&serde_json::json!({}), 8).0.is_err());
}

#[test]
fn controlled_defaults_observe_cancellation() {
    let mut callback = |_| false;
    assert!(Authored::from_value_controlled(&DslValue::Object(Vec::new()), &mut NativeDecodeControl::new(1 << 20, &mut callback)).is_err());
}

#[test]
fn a_container_default_on_an_enum_fails_to_compile_like_serde() {
    let error = expand_from_value(&parse_quote! { #[value(default)] enum Choice { A { count: u32 } } }).expect_err("enum container default");
    assert!(error.to_string().contains("default"), "{error}");
}
