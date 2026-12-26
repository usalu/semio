//! 🔬️ Edits the BESTEST 600 document like the inspector does and checks that the shared branches give the same document as a full conversion.
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
use snapshot::EnergyModelSnapshot;
#[link(wasm_import_module = "test")]
extern "C" { fn say(at: *const u8, length: usize); fn now() -> f64; }
fn tell(text: String) { unsafe { say(text.as_ptr(), text.len()) } }
#[no_mangle]
pub extern "C" fn unit() {
    std::panic::set_hook(Box::new(|info| tell(format!("PANIC {info}"))));
    let mut held = EnergyModelSnapshot::from_model(&semio_s_plugin_energy_engine_bestest::model("600").unwrap()).unwrap();
    for step in 0..7 {
        let mut reference = held.to_reference().unwrap();
        match step {
            0 => reference.model.zones[0].name = "Renamed".into(),
            1 => { let mut zone = reference.model.zones[0].clone(); zone.id = semio_s_plugin_energy_engine_model::EntityId(900); reference.model.zones.push(zone); }
            2 => reference.model.surfaces[0].name = "South".into(),
            3 => reference.model.materials[0].name = "Brick".into(),
            4 => reference.model.people.clear(),
            5 => reference.model.name = "Other".into(),
            _ => {}
        }
        let began = unsafe { now() };
        let next = held.following(&reference).unwrap_or_else(|error| panic!("step {step}: {error}"));
        let shared = unsafe { now() } - began;
        let began = unsafe { now() };
        let whole = EnergyModelSnapshot::from_reference(&reference).unwrap();
        let full = unsafe { now() } - began;
        assert!(next == whole, "step {step} differs");
        whole.retire().unwrap();
        std::mem::replace(&mut held, next).retire().unwrap();
        tell(format!("step {step}: shared {shared:.1} ms, full {full:.1} ms"));
    }
    held.retire().unwrap();
    tell("done".into());
}
