//! 🪶️ Laws of the single-unit ephemeral write (`EphemeralWrite`) over the probe window transient: the latest write per window address wins, a foreign address or an oversized root refuses without touching any root, and the language-agnostic fixture `🧫️fixtures/✍️ephemeral-write-laws.json` states every case once for this registry and for its independent TypeScript reducer.
use super::*;
use super::transient_root_tests::{register, ProbeMainOwner, ProbeTransient, ProbeTransientMutation};

const FIXTURE: &str = include_str!("../🧫️fixtures/✍️ephemeral-write-laws.json");

fn view(window_id: &str, kind: &str) -> ViewModel {
    ViewModel {
        window_id: Some(window_id.into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: window_id.into(), window_kind_id: kind.into() }, semio_framework::ViewWindowInstance { id: "w-side".into(), window_kind_id: "probe.side".into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

fn root(registry: &mut WindowTransientOwnerRegistry, view: &ViewModel) -> (ProbeTransient, u64) {
    let authority = registry.capture(Some(view)).expect("capture").expect("registered window kind");
    (authority.snapshot.get::<ProbeMainOwner>().cloned().unwrap_or_default(), authority.generation)
}

fn close(registry: &mut WindowTransientOwnerRegistry) {
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
    for _ in 0..65_536 {
        if registry.terminal_is_empty() { break; }
        crate::window_mutation_tests::tests::original_step_turn(grant, |effect| {
            let before = effect.performed_work();
            let progress = registry.close_step(effect).unwrap().progress().unwrap_or_default();
            ((), semio_framework_value::RetainedCloneStep::Progress(progress), effect.performed_work() - before)
        }).expect("the quoted grant admits the registry close turn");
    }
    assert!(registry.terminal_is_empty());
}

fn write_of(row: &serde_json::Value) -> EphemeralWrite {
    let label = row["label"].as_str().map(str::to_owned).unwrap_or_else(|| "x".repeat(row["labelBytes"].as_u64().expect("label or labelBytes") as usize));
    let window = row["window"].as_str().expect("window");
    let kind = if window == "w-side" { "probe.side" } else { "probe.main" };
    let mutation = ProbeTransientMutation::Snapshot { transient: ProbeTransient { label, count: row["count"].as_u64().expect("count") as u32 } };
    if kind == "probe.main" { EphemeralWrite::of::<ProbeMainOwner>(window, mutation) } else { EphemeralWrite::of::<super::transient_root_tests::ProbeSideOwner>(window, mutation) }
}

/// ⚖️ LAW: replaying the fixture's cases through `write_latest` the way the typed operation's one unit does (latest write per address, all addresses checked first, one receipt per applied write) reaches exactly the fixture's root, refusal code and generation delta.
#[test]
fn the_fixture_cases_reach_their_expected_root_refusal_and_generation() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    assert_eq!(fixture["law"]["maximumWritesPerEmit"].as_u64(), Some(EPHEMERAL_WRITE_MAXIMUM as u64));
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mut registry = WindowTransientOwnerRegistry::default();
        register(&mut registry).expect("every owner registers");
        let main = view(fixture["window"]["id"].as_str().unwrap(), fixture["window"]["kind"].as_str().unwrap());
        let (initial, generation_before) = root(&mut registry, &main);
        assert_eq!(initial, ProbeTransient::default(), "{name}: the initial root is the default root");
        let mut authority = registry.capture(Some(&main)).expect("capture").expect("registered window kind");
        let writes: Vec<EphemeralWrite> = case["writes"].as_array().expect("writes").iter().map(write_of).collect();
        let mut applied = 0u64;
        let mut refusal: Option<String> = None;
        'unit: {
            for write in &writes {
                if write.window_id() != authority.window_id || write.window_kind_id() != authority.window_kind_id {
                    refusal = Some("window-transient.address".into());
                    break 'unit;
                }
            }
            for index in 0..writes.len() {
                if EphemeralWrite::is_superseded(&writes, index) { continue }
                match registry.write_latest(&authority, &writes[index]) {
                    Ok(receipt) => {
                        authority.generation = receipt.generation_after;
                        applied += 1;
                    }
                    Err(fault) => {
                        refusal = Some(fault.code.0.clone());
                        break 'unit;
                    }
                }
            }
        }
        let (after, generation_after) = root(&mut registry, &main);
        let expect = &case["expect"];
        assert_eq!(refusal.as_deref(), expect["refusal"].as_str(), "{name}: refusal");
        assert_eq!(applied, expect["applied"].as_u64().unwrap(), "{name}: applied writes");
        assert_eq!(generation_after - generation_before, expect["generationDelta"].as_u64().unwrap(), "{name}: generation delta");
        assert_eq!((after.label.as_str(), u64::from(after.count)), (expect["root"]["label"].as_str().unwrap(), expect["root"]["count"].as_u64().unwrap()), "{name}: root");
        drop(authority);
        close(&mut registry);
    }
}

/// ⚖️ LAW: a write captured against a replaced document is refused by the registry and applies nothing.
#[test]
fn a_write_of_a_replaced_document_is_refused() {
    let mut registry = WindowTransientOwnerRegistry::default();
    register(&mut registry).expect("every owner registers");
    let main = view("w-main", "probe.main");
    let authority = registry.capture(Some(&main)).expect("capture").expect("registered window kind");
    registry.document_generation += 1;
    let write = EphemeralWrite::of::<ProbeMainOwner>("w-main", ProbeTransientMutation::Snapshot { transient: ProbeTransient { label: "stale".into(), count: 1 } });
    assert_eq!(registry.write_latest(&authority, &write).err().map(|fault| fault.code.0).as_deref(), Some("window-transient.document-generation"));
    assert_eq!(root(&mut registry, &main).0, ProbeTransient::default(), "the root was never touched");
    drop(authority);
    close(&mut registry);
}

/// ⚖️ LAW: the supersession test is positional — only a LATER write of the same address supersedes — so exactly one write per address is left in any order.
#[test]
fn only_a_later_write_of_the_same_address_supersedes_an_earlier_one() {
    let write = |window: &str, count: u32| EphemeralWrite::of::<ProbeMainOwner>(window, ProbeTransientMutation::Snapshot { transient: ProbeTransient { label: String::new(), count } });
    let writes = [write("w-main", 1), write("w-other", 2), write("w-main", 3)];
    let survivors: Vec<usize> = (0..writes.len()).filter(|index| !EphemeralWrite::is_superseded(&writes, *index)).collect();
    assert_eq!(survivors, vec![1, 2]);
}
