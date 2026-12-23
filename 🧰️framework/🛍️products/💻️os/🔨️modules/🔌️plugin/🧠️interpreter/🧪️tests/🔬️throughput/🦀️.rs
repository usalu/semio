use semio_framework_actor::{OriginalGuestExecutionBudget, RetainedTurnInput};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin_interpreter::{CoreModule, Value};
use semio_plugin_interpreter_instance::{CoreInstanceOpening, CoreOriginalInvocationStatus};
use semio_plugin_interpreter_instance::*;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn clock() -> Option<u64> {
    Some(1000)
}

struct Fixture {
    bytes: Vec<u8>,
    argument: i32,
    expected: i32,
    floor: f64,
}

fn fixture() -> Fixture {
    let json: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🏎️throughput.json")).expect("throughput fixture matches its language-neutral schema");
    assert_eq!(json["version"], 1);
    let bytes = json["moduleHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    Fixture { bytes, argument: json["argument"].as_i64().unwrap() as i32, expected: json["expected"].as_i64().unwrap() as i32, floor: json["minimumFuelPerSecond"].as_f64().unwrap() }
}

fn wasmtime_work(bytes: &[u8], argument: i32) -> i32 {
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, bytes).unwrap();
    let mut store = wasmtime::Store::new(&engine, ());
    let instance = wasmtime::Instance::new(&mut store, &module, &[]).unwrap();
    instance.get_typed_func::<i32, i32>(&mut store, "work").unwrap().call(&mut store, argument).unwrap()
}

fn run_export_timed(bytes: &[u8], arguments: &[Value], fuel: u64) -> (Option<Vec<Value>>, u64, Duration) {
    let module = Arc::new(CoreModule::parse(bytes).unwrap());
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 8_000_000, maximum_capacity_bytes: 8_000_000, maximum_release_bytes: 8_000_000, maximum_depth: 16 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(198), Generation(1), stock, clock, 10_000_000, 4_000_000_000);
    let mut epoch = 1;
    let mut owner = caller.turn(stock, |cx| { cx.bind_original_source_epoch(epoch)?; CoreInstanceOpening::begin(&module, cx) }).unwrap().unwrap();
    while !owner.resources_ready() {
        epoch += 1;
        caller.turn(stock, |cx| { cx.bind_original_source_epoch(epoch)?; owner.advance(&module, cx) }).unwrap();
    }
    epoch += 1;
    assert!(caller.turn(stock, |cx| { cx.bind_original_source_epoch(epoch)?; owner.begin_function_step(&module, 0, arguments, cx) }).unwrap());
    let (mut posted_total, mut elapsed) = (0, Duration::ZERO);
    for _ in 0..10_000_000 {
        epoch += 1;
        let started = Instant::now();
        let (call, posted) = caller.turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            let input = RetainedTurnInput { grant: cx.retained_grant(), ..RetainedTurnInput::borrow_original(cx)? };
            let before = cx.fuel_remaining();
            let call = owner.advance_scalar(&module, OriginalGuestExecutionBudget { input, fuel, deadline_us: cx.deadline_us() }, cx)?;
            Ok((call, before - cx.fuel_remaining()))
        }).unwrap();
        elapsed += started.elapsed();
        posted_total += posted;
        if call.result.unwrap() == CoreOriginalInvocationStatus::Complete {
            break;
        }
    }
    let values = owner.invocation_values().map(<[Value]>::to_vec);
    for _ in 0..64 {
        if owner.terminal_is_empty() {
            break;
        }
        epoch += 1;
        caller.turn(stock, |cx| { cx.bind_original_source_epoch(epoch)?; owner.close_step(&module, cx) }).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.retire(stock);
    (values, posted_total, elapsed)
}

/// 🏁️ Law: calls, branches, loops, loads and stores post exactly the fuel of the per-instruction path whatever the call granularity, and agree with Wasmtime.
#[test]
fn control_calls_and_memory_post_the_same_fuel_whatever_the_window() {
    let fixture = fixture();
    let reference = wasmtime_work(&fixture.bytes, 40);
    let (single_values, single_posted, _) = run_export_timed(&fixture.bytes, &[Value::I32(40)], 1);
    let (window_values, window_posted, _) = run_export_timed(&fixture.bytes, &[Value::I32(40)], 1_000_000);
    assert_eq!(single_values, Some(vec![Value::I32(reference)]));
    assert_eq!(window_values, single_values);
    assert_eq!(window_posted, single_posted, "windowed posting never changes the fuel ledger");
}

/// 🏎️ Law: the interpreter agrees with Wasmtime on the language-neutral fixture and sustains its declared fuel per second.
#[test]
fn the_interpreter_sustains_the_declared_fuel_per_second() {
    let fixture = fixture();
    assert_eq!(wasmtime_work(&fixture.bytes, fixture.argument), fixture.expected);
    let mut best = 0.0f64;
    for _ in 0..3 {
        let (values, posted, elapsed) = run_export_timed(&fixture.bytes, &[Value::I32(fixture.argument)], 1_000_000);
        assert_eq!(values, Some(vec![Value::I32(fixture.expected)]));
        best = best.max(posted as f64 / elapsed.as_secs_f64());
    }
    eprintln!("interpreter throughput: {best:.0} fuel per second (floor {:.0})", fixture.floor);
    assert!(best >= fixture.floor, "interpreter sustains {best:.0} fuel per second, below the declared floor {:.0}", fixture.floor);
}

fn control_fixture() -> (Vec<u8>, Vec<(i32, i32)>) {
    let json: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🧭️burst-control.json")).expect("burst control fixture matches its language-neutral schema");
    assert_eq!(json["version"], 1);
    let bytes = json["moduleHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let cases = json["cases"].as_array().unwrap().iter().map(|case| (case["argument"].as_i64().unwrap() as i32, case["expected"].as_i64().unwrap() as i32)).collect();
    (bytes, cases)
}

/// 🧭️ Law: nested typed blocks, br_table, br_if, select, if/else results, looping labels with parameters, returns from inside labels and calls post exactly the fuel of the per-instruction path whatever the call granularity, and agree with Wasmtime and the language-neutral expectations.
#[test]
fn structured_control_and_calls_post_the_same_fuel_whatever_the_window() {
    let (bytes, cases) = control_fixture();
    for (argument, expected) in cases {
        assert_eq!(wasmtime_work(&bytes, argument), expected, "Wasmtime agrees with the fixture for {argument}");
        let (single_values, single_posted, _) = run_export_timed(&bytes, &[Value::I32(argument)], 1);
        for fuel in [3, 17, 1_000_000] {
            let (values, posted, _) = run_export_timed(&bytes, &[Value::I32(argument)], fuel);
            assert_eq!(values, single_values, "result for {argument} with {fuel} per call");
            assert_eq!(posted, single_posted, "posted fuel for {argument} with {fuel} per call");
        }
        assert_eq!(single_values, Some(vec![Value::I32(expected)]));
    }
}

/// 📏️ Law: every load and store width, signed and unsigned, moves the same bytes on the burst and the per-instruction path, and agrees with Wasmtime and the language-neutral expectations.
#[test]
fn every_memory_access_width_agrees_with_wasmtime_whatever_the_window() {
    let json: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/📏️memory-widths.json")).expect("memory width fixture matches its language-neutral schema");
    assert_eq!(json["version"], 1);
    let bytes: Vec<u8> = json["moduleHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &bytes).unwrap();
    for case in json["cases"].as_array().unwrap() {
        let [argument, expected] = ["argument", "expected"].map(|key| case[key].as_str().unwrap().parse::<i64>().unwrap());
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = wasmtime::Instance::new(&mut store, &module, &[]).unwrap();
        assert_eq!(instance.get_typed_func::<i64, i64>(&mut store, "work").unwrap().call(&mut store, argument).unwrap(), expected, "Wasmtime agrees with the fixture for {argument}");
        for fuel in [1, 1_000_000] {
            assert_eq!(run_export_timed(&bytes, &[Value::I64(argument)], fuel).0, Some(vec![Value::I64(expected)]), "{argument} with {fuel} per call");
        }
    }
}
