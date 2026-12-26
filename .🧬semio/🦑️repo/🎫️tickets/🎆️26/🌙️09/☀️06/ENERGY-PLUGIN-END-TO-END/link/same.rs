//! ⚖️ The directly built document against the one the bounded receiver gives, for every bundled case, a model that fills every collection, and both through the pack.
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_artifact_energy_model_snapshot_bridge as bridge;
use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_framework_value::{DslValue, FromValue, ToValue};
use snapshot::EnergyModelSnapshot;
#[link(wasm_import_module = "test")]
extern "C" { fn say(at: *const u8, length: usize); fn now() -> f64; }
fn tell(text: String) { unsafe { say(text.as_ptr(), text.len()) } }
fn timed<T>(run: impl FnOnce() -> T) -> (T, f64) { let began = unsafe { now() }; let value = run(); (value, unsafe { now() } - began) }
/// 🔍️ Names the first places where two values differ, an order of keys included.
fn differing(at: &str, a: &DslValue, b: &DslValue) {
    match (a, b) {
        (DslValue::Object(x), DslValue::Object(y)) => {
            let keys = |fields: &Vec<(String, DslValue)>| fields.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>();
            let (mut x_keys, mut y_keys) = (keys(x), keys(y)); x_keys.sort(); y_keys.sort();
            if x_keys != y_keys { tell(format!("{at}: keys {x_keys:?} against {y_keys:?}")); }
            for (key, value) in x { if let Some(other) = b.get(key) { differing(&format!("{at}.{key}"), value, other); } }
        }
        (DslValue::Array(x), DslValue::Array(y)) if x.len() == y.len() => for (index, (x, y)) in x.iter().zip(y).enumerate().take(1) { differing(&format!("{at}[{index}]"), x, y); },
        _ if a != b => tell(format!("{at}: {a:?} against {b:?}").chars().take(300).collect()),
        _ => {}
    }
}
fn check(name: &str, value: DslValue) {
    let (direct, fast) = timed(|| EnergyModelSnapshot::from_document(value.clone()).unwrap());
    let (received, slow) = timed(|| bridge::receive_stepped::<EnergyModelSnapshot>(value.clone()).unwrap());
    assert!(direct == received, "{name} differs");
    assert!(direct.to_value() == received.to_value(), "{name} restates another value");
    differing(name, &value, &direct.to_value());
    let packed = direct.encode_pack();
    assert!(packed == received.encode_pack(), "{name} packs differently");
    let (unpacked, unpack) = timed(|| EnergyModelSnapshot::decode_pack(&packed).unwrap());
    let (parsed, parse) = timed(|| EnergyModelSnapshot::parse_dsl(&direct.print_dsl()).unwrap());
    assert!(unpacked == direct && parsed == direct, "{name} does not survive its carriers");
    for owner in [direct, received, unpacked, parsed] { owner.retire().unwrap(); }
    tell(format!("{name}: same; direct {fast:.0} ms, received {slow:.0} ms, pack {unpack:.0} ms, text {parse:.0} ms"));
}
#[no_mangle]
pub extern "C" fn unit() {
    std::panic::set_hook(Box::new(|info| tell(format!("PANIC {info}"))));
    for case in semio_s_plugin_energy_engine_bestest::CASES {
        let Ok(model) = std::panic::catch_unwind(|| semio_s_plugin_energy_engine_bestest::model(case)) else { continue };
        if let Some(model) = model.into_iter().next() { check(case, EnergyModelSnapshot::document_value(&model)); }
    }
    let mut extra = EnergyModelSnapshot::document_value(&semio_s_plugin_energy_engine_bestest::model("600").unwrap());
    if let DslValue::Object(fields) = &mut extra { if let DslValue::Object(inside) = &mut fields[1].1 { inside.push(("colour".into(), DslValue::Bool(true))); } }
    tell(format!("unknown field refused: {}", EnergyModelSnapshot::from_document(extra).map(|_| ()).unwrap_err()));
    let wrong = [("model.zones", DslValue::Null), ("model.spaces", DslValue::Array(vec![DslValue::Object(vec![("id".into(), DslValue::Bool(true))])])), ("model.site", DslValue::object([("latitude_deg".to_string(), DslValue::String("north".into()))])), ("model", DslValue::Null), ("schema", DslValue::Null)];
    for (at, bad) in wrong {
        let model = semio_s_plugin_energy_engine_bestest::model("600").into_iter().next().unwrap();
        let DslValue::Object(mut fields) = EnergyModelSnapshot::document_value(&model) else { panic!() };
        let mut path = at.split('.');
        let slot = fields.iter_mut().find(|(key, _)| Some(key.as_str()) == path.clone().next()).unwrap();
        path.next();
        match (path.next(), &mut slot.1) { (Some(inner), DslValue::Object(inside)) => inside.iter_mut().find(|(key, _)| key == inner).unwrap().1 = bad, (_, whole) => *whole = bad }
        let ours = EnergyModelSnapshot::from_document(DslValue::Object(fields)).map(|_| ()).map_err(|error| error.to_string());
        tell(format!("{at} refused: {}", ours.unwrap_err()));
    }
    let _ = <String as FromValue>::from_value(DslValue::String("done".into())).map(tell);
}
