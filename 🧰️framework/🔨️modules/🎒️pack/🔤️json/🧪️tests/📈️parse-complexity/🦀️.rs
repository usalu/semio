//! 📈️ Parse time grows linearly with document size for every document shape, and a run of plain bytes meters exactly like the same bytes parsed one step at a time.
use semio_framework_pack_json::{parse,to_dsl_value,to_json_string,JsonMemberPolicy,JsonParseCursor};
use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::time::{Duration,Instant};

const SMALL: usize = 2000;
const GROWTH: usize = 8;
const LINEAR_CEILING: f64 = 2.0 * GROWTH as f64;

fn shapes(n: usize) -> Vec<(&'static str, String)> {
    let join = |items: Vec<String>| items.join(",");
    vec![
        ("wide-array", format!("[{}]", join((0..n).map(|i| i.to_string()).collect()))),
        ("wide-object", format!("{{{}}}", join((0..n).map(|i| format!("\"k{i}\":{i}")).collect()))),
        ("descending-object", format!("{{{}}}", join((0..n).rev().map(|i| format!("\"k{i:08}\":{i}")).collect()))),
        ("long-string", format!("\"{}\"", "a".repeat(n))),
        ("long-number", format!("[0.{}]", "7".repeat(n))),
        ("padded", format!("[{}1{}]", " ".repeat(n), "\n".repeat(n))),
        ("rows", format!("[{}]", join((0..n / 8).map(|i| format!("{{\"a\":{i},\"b\":[1,2.5,\"x\"]}}")).collect()))),
        ("pretty",format!("{{\n  \"rows\": [\n{}\n  ]\n}}",join((0..n/16).map(|i|format!("    {{\n      \"id\": {i},\n      \"label\": \"row number {i} with a longer descriptive text\",\n      \"tags\": [\"alpha\", \"beta\"]\n    }}")).collect()))),
        ("deep", format!("{}{}", "[".repeat(n.min(100)), "]".repeat(n.min(100)))),
    ]
}

fn fastest(text: &str) -> Duration {
    (0..3).map(|_| { let start = Instant::now(); parse(text, JsonMemberPolicy::Reject).unwrap(); start.elapsed() }).min().unwrap()
}

#[test]
fn parse_time_grows_linearly_with_document_size() {
    let (small, large) = (shapes(SMALL), shapes(SMALL * GROWTH));
    for ((name, little), (_, big)) in small.iter().zip(&large) {
        if *name == "deep" { continue; }
        let (before, after) = (fastest(little).as_secs_f64().max(1e-4), fastest(big).as_secs_f64());
        assert!(after / before < LINEAR_CEILING, "{name}: {GROWTH}x input took {:.1}x time", after / before);
    }
}

#[test]
fn bulk_runs_parse_to_the_same_value_as_the_oracle() {
    for (name, text) in shapes(SMALL) {
        let oracle: serde_json::Value = serde_json::from_str(&text).unwrap();
        let value = parse(&text, JsonMemberPolicy::Reject).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&to_json_string(&to_dsl_value(&value))).unwrap(), oracle, "{name}");
    }
}


fn metered(text: &str, units: usize) -> (u64, usize, usize, String) {
    let mut cursor = JsonParseCursor::new(JsonMemberPolicy::Reject);
    let mut accepted = |_: _| true;
    let mut control = NativeDecodeControl::new(1 << 26, &mut accepted);
    let mut wallet = AuthoringWallet::new(RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 }, 1 << 24);
    let (mut work, mut items, mut copied) = (0, 0, 0);
    loop {
        let depth = cursor.normal_step_demands(text).unwrap().depth;
        let grant = RetainedCloneGrant { maximum_items: units, maximum_depth: depth, ..wallet.remaining() };
        let turn = wallet.run(grant, units as u64, |effect| cursor.step(text, units, &mut control, effect)).unwrap().expect("quote admitted");
        wallet.post(cursor.normal_step_progress()).unwrap();
        work += cursor.last_turn_work();
        items += cursor.normal_step_progress().copied_items;
        copied += cursor.normal_step_progress().copied_bytes;
        if let Some(value) = turn.output.unwrap() { return (work, items, copied, to_json_string(&to_dsl_value(&value))); }
    }
}

#[test]
fn a_bulk_run_costs_the_same_work_and_receipts_as_the_same_steps_taken_alone() {
    for (name, text) in shapes(SMALL / 8) {
        let single = metered(&text, 1);
        for units in [7, 64, 4096] {
            assert_eq!(metered(&text, units), single, "{name}: {units} units per turn");
        }
    }
}
