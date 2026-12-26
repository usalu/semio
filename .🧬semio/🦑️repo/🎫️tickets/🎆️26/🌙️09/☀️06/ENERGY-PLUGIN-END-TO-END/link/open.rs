//! 📂️ Opens two JSON documents, `one.json` and `hundred.json` beside the module, and says why one is refused.
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
use semio_framework_value::DslValue;
use snapshot::EnergyModelSnapshot;
#[link(wasm_import_module = "test")]
extern "C" { fn say(at: *const u8, length: usize); fn now() -> f64; }
fn tell(text: String) { unsafe { say(text.as_ptr(), text.len()) } }
#[no_mangle]
pub extern "C" fn unit() {
    std::panic::set_hook(Box::new(|info| tell(format!("PANIC {info}"))));
    for (name, text) in [("one", include_str!("/Users/ueli/.frz/energy-link/unit/one.json")), ("hundred", include_str!("/Users/ueli/.frz/energy-link/unit/hundred.json"))] {
        let began = unsafe { now() };
        let value = semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject);
        match value.map_err(|error| error.to_string()).and_then(|value| EnergyModelSnapshot::from_document(value).map_err(|error| error.to_string())) {
            Ok(opened) => { tell(format!("{name} opened in {:.0} ms", unsafe { now() } - began)); opened.retire().unwrap(); }
            Err(error) => tell(format!("{name} refused: {error}")),
        }
    }
}
