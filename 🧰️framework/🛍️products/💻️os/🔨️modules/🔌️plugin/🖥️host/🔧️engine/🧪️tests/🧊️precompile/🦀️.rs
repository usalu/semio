//! 🧊️ Cold compilation reaches the cache through `precompile_component` and is loaded file-backed.

use super::{SharedEngineConfig, build_shared_engine, load_compiled_component, precompile_to_cache};
use std::time::Instant;

fn on_demand_engine() -> wasmtime::Engine {
    let config = SharedEngineConfig { force_on_demand: true, fuel_metering: false, ..SharedEngineConfig::default() };
    semio_framework_async::block_on(build_shared_engine(config)).expect("engine builds").0
}

#[test]
fn precompiled_component_is_stored_atomically_and_loads_from_its_cache_entry() {
    let engine = on_demand_engine();
    let root = std::env::temp_dir().join(format!("semio-precompile-{}", std::process::id()));
    let path = root.join("engine").join("package.cwasm");
    let loaded = semio_framework_async::block_on(precompile_to_cache(&engine, b"(component)", &path)).expect("empty component compiles");
    assert!(loaded.is_some() && path.is_file(), "the compiled entry is stored and mapped");
    assert!(semio_framework_async::block_on(load_compiled_component(&engine, &path)).is_some(), "a later process loads the same entry");
    assert!(!root.join("engine").read_dir().unwrap().any(|entry| entry.unwrap().file_name().to_string_lossy().ends_with(".scratch")), "no scratch file outlives the rename");
    assert!(semio_framework_async::block_on(precompile_to_cache(&engine, b"not a component", &root.join("engine").join("bad.cwasm"))).is_err(), "invalid bytes are refused, not cached");
    std::fs::remove_dir_all(root).unwrap();
}

/// 🔬️ Measurement probe, not a law: `SEMIO_PRECOMPILE_PROBE_WASM=<file> SEMIO_PRECOMPILE_PROBE_MODE=precompile|legacy`, run under `/usr/bin/time -l`.
#[test]
#[ignore = "measures peak memory of one cold compile of the file named by SEMIO_PRECOMPILE_PROBE_WASM"]
fn precompile_peak_memory_probe() {
    let file = std::env::var("SEMIO_PRECOMPILE_PROBE_WASM").expect("SEMIO_PRECOMPILE_PROBE_WASM");
    let mode = std::env::var("SEMIO_PRECOMPILE_PROBE_MODE").expect("SEMIO_PRECOMPILE_PROBE_MODE");
    let out = std::path::PathBuf::from(std::env::var("SEMIO_PRECOMPILE_PROBE_OUT").expect("SEMIO_PRECOMPILE_PROBE_OUT"));
    let engine = on_demand_engine();
    let bytes = std::fs::read(&file).unwrap();
    let start = Instant::now();
    match mode.as_str() {
        "precompile" => assert!(semio_framework_async::block_on(precompile_to_cache(&engine, &bytes, &out)).unwrap().is_some()),
        "legacy" => {
            let component = wasmtime::component::Component::from_binary(&engine, &bytes).unwrap();
            semio_framework_async::block_on(super::store_compiled_component(&component, &out)).unwrap();
        }
        other => panic!("unknown probe mode {other}"),
    }
    println!("probe {mode} {} bytes -> {} bytes in {:?}", bytes.len(), std::fs::metadata(&out).unwrap().len(), start.elapsed());
}
