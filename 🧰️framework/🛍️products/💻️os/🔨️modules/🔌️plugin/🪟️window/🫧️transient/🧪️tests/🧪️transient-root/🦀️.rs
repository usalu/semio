//! 🫧️ Laws of the whole-root transient declarations (`transient_root!`, `window_transient_owners!`, audit K3) over a probe
//! state: the wire of the one mutation, its diff and inverse, every codec round trip, the footprint, and the window owners'
//! registration, snapshot read and addressing.
#[cfg(test)]
use pack::snapshot::ArtifactPack;
#[cfg(test)]
use pack::snapshot::ArtifactDsl;

use semio_os_kernel as protocol;
use semio_os_kernel as store;

/// 🧪️ A probe window-transient root.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProbeTransient {
    pub label: String,
    pub count: u32,
}

semio_framework_value::artifact_retire_struct!(ProbeTransient { label, count });

semio_plugin::transient_root! {
    state: ProbeTransient,
    mutation: ProbeTransientMutation,
    diff: ProbeTransientDiff,
    owner: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🧪️transient-root",
    kind: "set-window-transient",
    display_name: "Set Probe Window Transient",
    payload_schema: "probe.windowtransient",
    envelope: "s.test.probe.windowtransient",
    extension: "probewindowtransient",
    fields: { label: String, count: u32 },
}

semio_plugin::window_transient_owners! {
    state: ProbeTransient,
    mutation: ProbeTransientMutation,
    windows: { ProbeMainOwner => "probe.main", ProbeSideOwner => "probe.side" },
}

#[doc(hidden)]
pub fn probe() -> ProbeTransient {
    ProbeTransient { label: "drag".into(), count: 3 }
}

/// ⚖️ LAW: the one mutation's wire is `{"kind":"snapshot","transient":…}` in text and binary alike, it parses back, installs
/// its root over any base, and its inverse restores that base; a wire naming one member twice is refused.
#[test]
fn the_snapshot_mutation_replaces_the_whole_root_and_inverts_to_the_base() {
    use protocol::{ColdMutation, Mutation, MutationDiff, OpBinary, OpText};
    let mutation = ProbeTransientMutation::Snapshot { transient: probe() };
    let text = mutation.print_op();
    assert_eq!(text, r#"{"kind":"snapshot","transient":{"label":"drag","count":3}}"#, "the wire of the one mutation");
    assert_eq!(ProbeTransientMutation::parse_op(&text).expect("the text parses"), mutation);
    assert_eq!(ProbeTransientMutation::decode_op(&mutation.encode_op().expect("encodes")).expect("decodes"), mutation);
    let base = ProbeTransient { label: "base".into(), count: 1 };
    assert_eq!(protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("applies"), probe(), "the root is replaced whole");
    assert_eq!(mutation.inverse(&base).expect("inverts"), vec![ProbeTransientMutation::Snapshot { transient: base }], "the inverse restores the base");
    assert_eq!(mutation.descriptor().semantic_kind, "set-window-transient");
    assert!(ProbeTransientMutation::parse_op(r#"{"kind":"snapshot","transient":{"label":"x","count":1,"count":2}}"#).is_err(), "a repeated member is refused");
}

/// ⚖️ LAW: the snapshot mutation's diff is sparse — only the slots where the requested root differs from the base — it is empty for an
/// identical root, and its inverse diff restores exactly those slots.
#[test]
fn the_snapshot_diff_sets_only_the_differing_fields() {
    use protocol::{ColdDiffAlgebra, DiffAlgebra, ColdMutation, Mutation};
    let base = ProbeTransient { label: "drag".into(), count: 1 };
    let mutation = ProbeTransientMutation::Snapshot { transient: probe() };
    let diff = mutation.diff(&base).diff().clone();
    assert_eq!((diff.label.as_ref(), diff.count), (None, Some(3)), "only the changed field is carried");
    assert_eq!(diff.inverse(&base), ProbeTransientDiff { label: None, count: Some(1) }, "the inverse is the base value of the set slots");
    assert!(mutation.diff(&probe()).diff().is_empty(), "an identical root changes nothing");
}

/// ⚖️ LAW: the root's DSL and pack round trip through its semio envelope, an empty body or pack reads the default root, and a
/// pack of another envelope is refused.
#[test]
fn the_root_codecs_round_trip_through_their_envelope() {
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    assert_eq!(ProbeTransient::parse_dsl(&probe().print_dsl()).expect("the DSL parses"), probe());
    assert_eq!(ProbeTransient::decode_pack(&probe().encode_pack()).expect("the pack decodes"), probe());
    assert_eq!(ProbeTransient::decode_pack(&[]).expect("an empty pack"), ProbeTransient::default());
    assert_eq!(<ProbeTransient as ArtifactDsl>::EXTENSION, "probewindowtransient");
    let foreign = store::semio_format::wrap_binary(&store::semio_format::SemioEnvelope::from_envelope_id("s.test.other.windowtransient", store::semio_format::Component::Pack, 1).expect("envelope"), b"{}");
    assert!(ProbeTransient::decode_pack(&foreign).is_err(), "a pack of another envelope is refused");
}

/// ⚖️ LAW: one publication is one admitted item sized by the encoded root, and the transfer moves the root out unchanged.
#[test]
fn the_footprint_is_one_item_of_the_encoded_root() {
    let mutation = ProbeTransientMutation::Snapshot { transient: probe() };
    let footprint = mutation.footprint().expect("an admissible footprint");
    assert_eq!((footprint.work_items, footprint.retained_bytes), (1, r#"{"label":"drag","count":3}"#.len()));
    assert_eq!(mutation.into_state(), probe());
}

/// ⚖️ LAW: every declared window kind registers once (a second registration is refused), and `addressed` installs the root in
/// the view's own window of a declared kind, refusing a view without a window, a stale window and an undeclared kind.
#[test]
fn the_window_owners_register_once_and_address_the_views_own_window() {
    let mut registry = semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry::default();
    register(&mut registry).expect("every owner registers");
    assert!(register(&mut registry).is_err(), "a kind registers once");
    let window = |id: &str, kind: &str| semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() };
    let view = |window_id: Option<&str>| semio_framework::ViewModel {
        window_id: window_id.map(str::to_string),
        window_instances: vec![window("w-main", "probe.main"), window("w-side", "probe.side"), window("w-other", "other.kind")],
        ..semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    for (id, kind) in [("w-main", "probe.main"), ("w-side", "probe.side")] {
        let mutation = addressed(&view(Some(id)), probe()).expect("a declared window");
        assert_eq!((mutation.window_id(), mutation.window_kind_id()), (id, kind));
    }
    let code = |result: Result<semio_plugin_window_transient::window_transient::WindowTransientMutation, semio_framework::Fault>| result.err().map(|fault| fault.code.0);
    assert_eq!(code(addressed(&view(None), probe())).as_deref(), Some("window-transient.window-required"));
    assert_eq!(code(addressed(&view(Some("gone")), probe())).as_deref(), Some("window-transient.window-stale"));
    assert_eq!(code(addressed(&view(Some("w-other")), probe())).as_deref(), Some("window-transient.kind-unknown"));
    assert_eq!(from_snapshot(None), ProbeTransient::default(), "no snapshot reads the default root");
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
/// ⚖️ LAW: a close that only waits for a held window snapshot reports that wait instead of progress for ever, and completes once the snapshot returns.
#[test]
fn a_held_window_snapshot_blocks_the_registry_close_until_it_returns() {
    use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
    let mut registry = semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry::default();
    register(&mut registry).expect("every owner registers");
    let view = semio_framework::ViewModel {
        window_id: Some("w-main".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "w-main".into(), window_kind_id: "probe.main".into() }],
        ..semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let held = registry.capture(Some(&view)).expect("capture").expect("a declared window");
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };
    let turn = |registry: &mut semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry| {
        crate::window_mutation_tests::tests::original_step_turn(grant, |effect| {
            let before = effect.performed_work();
            let step = registry.close_step(effect).unwrap();
            let receipt = semio_framework_value::RetainedCloneStep::Progress(step.progress().unwrap_or_default());
            (step, receipt, effect.performed_work() - before)
        })
        .expect("the quoted grant admits the registry close turn")
    };
    assert!((0..4_096).any(|_| matches!(turn(&mut registry), PluginLifecycleStep::Blocked { .. })), "a held read must be reported as a wait");
    assert!(!registry.terminal_is_empty());
    crate::window_mutation_tests::tests::close_with(held, || {});
    for _ in 0..65_536 {
        if registry.terminal_is_empty() {
            break;
        }
        turn(&mut registry);
    }
    assert!(registry.terminal_is_empty());
}
