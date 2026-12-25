//! 🌱️ Native receiving fills a field its source does not hold from the record's own `Default`, exactly as serde's container default does, and funds the heap of that one field in the step that places it.
//! @see https://serde.rs/container-attrs.html#default
use crate::*;
use crate::driver;
const BODY: usize = 4096;

#[derive(Clone, Debug, PartialEq, crate::RetireOwned, crate::NativeReceive, crate::FromValue, serde::Deserialize)]
#[value(crate = "crate", native_owned = "crate", default)]
#[serde(default)]
struct Sun { enabled: bool, azimuth: f64, color: String, layers: Vec<String>, label: Option<String>, #[value(default)] #[serde(default)] plain: f64 }
impl Default for Sun {
    fn default() -> Self { Self { enabled: true, azimuth: 45.0, color: "#ffffff".into(), layers: vec!["base".into(), "roads".into()], label: Some("sun".into()), plain: 5.0 } }
}

fn receive(input: &serde_json::Value) -> (Sun, usize) {
    let mut bank = driver::bank();
    let source = driver::admit(&mut bank, DslValue::from(input));
    let mut receiver = <Sun as NativeReceive<DslValue>>::receiver();
    let mut trace = driver::Trace::default();
    let value = driver::receive_traced(&mut receiver, source.borrow(), &mut bank, BODY, None, None, &mut trace).expect("receives").expect("publishes");
    let published = value.clone();
    driver::retire(value, &mut bank);
    driver::close(&mut receiver, &mut bank, BODY);
    drop(receiver);
    driver::close_source(source, &mut bank);
    (published, trace.shapes.iter().map(|shape| shape[1]).sum())
}

#[test]
fn absent_fields_agree_with_the_serde_container_default() {
    for input in [serde_json::json!({}), serde_json::json!({ "azimuth": 10.5 }), serde_json::json!({ "color": "#000000", "layers": [] }), serde_json::json!({ "enabled": false, "azimuth": 0.0, "color": "", "layers": ["a"], "label": null, "plain": 1.0 })] {
        assert_eq!(receive(&input).0, serde_json::from_value::<Sun>(input.clone()).expect("oracle"), "{input}");
    }
}

#[test]
fn an_absent_text_funds_exactly_what_the_same_present_text_funds() {
    let present = serde_json::json!({ "enabled": true, "azimuth": 1.0, "color": "#ffffff", "layers": [], "label": null, "plain": 1.0 });
    let mut absent = present.clone();
    absent.as_object_mut().expect("object").remove("color");
    assert_eq!(receive(&absent), receive(&present));
}

#[test]
fn a_cut_receive_retires_every_placed_default() {
    for cut in 0..64 {
        let mut bank = driver::bank();
        let source = driver::admit(&mut bank, DslValue::Object(Vec::new()));
        driver::lifecycle(<Sun as NativeReceive<DslValue>>::receiver(), source, &mut bank, BODY, Some(cut), |_: &Sun| {}).expect("cut receive");
    }
}
