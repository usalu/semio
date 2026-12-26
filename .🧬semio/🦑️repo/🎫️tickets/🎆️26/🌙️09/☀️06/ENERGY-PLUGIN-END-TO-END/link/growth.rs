//! 📈️ How the conversion of a document grows with its zones, and what one renamed zone costs then.
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
use semio_s_plugin_energy_engine_model::EntityId;
use snapshot::EnergyModelSnapshot;
#[link(wasm_import_module = "test")]
extern "C" { fn say(at: *const u8, length: usize); fn now() -> f64; }
fn tell(text: String) { unsafe { say(text.as_ptr(), text.len()) } }
fn timed<T>(label: &str, run: impl FnOnce() -> T) -> T { let began = unsafe { now() }; let value = run(); tell(format!("  {label}: {:.0} ms", unsafe { now() } - began)); value }
#[no_mangle]
pub extern "C" fn unit() {
    std::panic::set_hook(Box::new(|info| tell(format!("PANIC {info}"))));
    let base = semio_s_plugin_energy_engine_bestest::model("600").unwrap();
    for zones in [1_u32, 10, 20, 40] {
        let mut model = base.clone();
        for copy in 1..zones {
            let shift = |id: EntityId| EntityId(id.0 + copy * 1000);
            for zone in &base.zones { let mut zone = zone.clone(); zone.id = shift(zone.id); model.zones.push(zone); }
            for face in &base.surfaces { let mut face = face.clone(); face.id = shift(face.id); face.zone_id = shift(face.zone_id); model.surfaces.push(face); }
            for window in &base.fenestrations { let mut window = window.clone(); window.id = shift(window.id); window.surface_id = shift(window.surface_id); model.fenestrations.push(window); }
        }
        tell(format!("{zones} zones, {} rows", model.zones.len() + model.surfaces.len() + model.fenestrations.len()));
        let value = timed("document value", || EnergyModelSnapshot::document_value(&model));
        let held = timed("receive the document", || EnergyModelSnapshot::from_document(value).unwrap());
        let mut reference = timed("project to rows", || held.to_reference().unwrap());
        reference.model.zones[0].name = "Renamed".into();
        let next = timed("follow one rename", || held.following(&reference).unwrap());
        timed("retire", || { next.retire().unwrap(); held.retire().unwrap() });
    }
}
