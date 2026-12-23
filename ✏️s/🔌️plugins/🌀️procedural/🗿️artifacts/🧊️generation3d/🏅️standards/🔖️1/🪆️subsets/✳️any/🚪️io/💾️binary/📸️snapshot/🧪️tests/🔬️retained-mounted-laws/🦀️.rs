use crate::snapshot::*;

fn synapse_digest(synapse: &semio_framework_artifact_flow_flow::SynapseSpec) -> u64 {
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    for field in [&synapse.id, &synapse.from, &synapse.from_port, &synapse.to, &synapse.to_port] {
        digest ^= field.len() as u64;
        digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        for byte in field.as_bytes() {
            digest ^= u64::from(*byte);
            digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    digest
}

const FUNDED: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 8 };

fn funded<T, E>(bank: &mut semio_framework_value_testing_admission::EffectBank, operation: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<T, E>) -> Result<T, E> {
    semio_framework_value_testing_admission::bank_primitive(bank, FUNDED, operation)
}

fn admit(bank: &mut semio_framework_value_testing_admission::EffectBank, session: &mut Generation3dMountedPackSession, value: u8) {
    loop {
        if let Some(exact) = session.next_retained_allocation_bytes().expect("P3 source allocation query") {
            let step = funded(bank, |effect| session.reserve_retained_allocation(exact, effect)).expect("P3 source allocation grant");
            assert!(step.progressed);
            continue;
        }
        session.admit_byte(value).expect("one admitted snapshot byte");
        return;
    }
}

fn close(bank: &mut semio_framework_value_testing_admission::EffectBank, session: &mut Generation3dMountedPackSession) {
    session.request_cancel();
    let admitted_allocation_bytes = session.retained_allocated_bytes();
    let mut released_allocation_bytes = 0;
    for _ in 0..100_000 {
        let maximum_bytes = session.next_retained_release_allocation_bytes().unwrap_or(0);
        let step = funded(bank, |effect| session.close_step(1, maximum_bytes, effect)).expect("P3 retained session close");
        if let mounted::RetainedTypedPackCloseStep::Pending { released_bytes, .. } = step {
            released_allocation_bytes += released_bytes;
        }
        if step == mounted::RetainedTypedPackCloseStep::Complete {
            assert!(session.terminal_is_empty());
            assert_eq!(released_allocation_bytes, admitted_allocation_bytes);
            return;
        }
    }
    panic!("P3 retained session did not reach terminal-empty close");
}

#[test]
fn non_empty_canonical_snapshot_round_trips_one_grant_at_a_time() {
    let mut expected = Generation3dSnapshot::default();
    let nested = semio_framework_artifact_flow_flow::neural::Dictionary::new().insert("enabled", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::Boolean(true)));
    let params = semio_framework_artifact_flow_flow::neural::Dictionary::new()
        .insert("gain", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::Decimal(2.5)))
        .insert("nested", semio_framework_artifact_flow_flow::neural::Value::Dictionary(nested));
    expected.host_snapshot.widgets.push(semio_framework_artifact_flow_flow::Widget::Neuron { id: "retained-neuron".into(), neuron_kind: "law".into(), params, input_ports: vec!["in".into()], output_ports: vec!["out".into()], preview: true });
    let mut expanded = semio_framework_artifact_flow_flow::OrderedSet::new();
    expanded.insert("answer".into());
    let preview = semio_framework_artifact_flow_flow::neural::Dictionary::new().insert("answer", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::String("visible".into())));
    expected.host_snapshot.widgets.push(semio_framework_artifact_flow_flow::Widget::OutputPreview { id: "retained-preview".into(), preview, expanded });
    expected.host_snapshot.widgets.push(semio_framework_artifact_flow_flow::Widget::Cluster { id: "retained-cluster".into(), name: "Cluster".into(), tree: Default::default(), flow: Default::default(), params: Default::default() });
    expected.host_snapshot.synapses.push(semio_framework_artifact_flow_flow::SynapseSpec { id: "retained-synapse".into(), from: "retained-neuron".into(), to: "retained-preview".into(), from_port: "out".into(), to_port: String::new() });
    expected.host_snapshot.layout.insert("retained-neuron".into(), semio_framework_artifact_flow_flow::WidgetLayout { x: 12.5, y: -8.25 });
    expected.host_snapshot.layout.insert("retained-preview".into(), semio_framework_artifact_flow_flow::WidgetLayout { x: 36.0, y: -8.25 });
    let mut values: semio_framework_artifact_playbook_playbook::PlaybookValues = semio_framework_artifact_playbook_playbook::PlaybookValues::new();
    values.insert(
        "nested".into(),
        semio_framework_value::DslValue::object([("array".to_string(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::Bool(true), semio_framework_value::DslValue::Null, semio_framework_value::DslValue::float(3.5)])), ("text".to_string(), semio_framework_value::DslValue::String("retained".to_string()))]),
    );
    expected.generation = semio_framework_artifact_playbook_playbook::GenerationPlayState {
        generations: vec![semio_framework_artifact_playbook_playbook::FormGeneration { id: "retained-generation".into(), name: "Generation".into(), values }],
        selected_generation_id: Some("retained-generation".into()),
        preview_text: Some("preview".into()),
    }
    .into();
    assert!(!expected.host_snapshot.widgets.is_empty());
    assert!(!expected.host_snapshot.synapses.is_empty());
    assert!(!expected.host_snapshot.layout.is_empty());
    let bytes = encode_mounted(&expected);
    assert_eq!(&bytes[..4], &GENERATION3D_MOUNTED_PREFIX);
    let mut bank = semio_framework_value_testing_admission::stocked_bank();
    let mut session = generation3d_mounted_pack_session(bytes.len(), 8_192).expect("P3 retained snapshot preflight");
    for (index, byte) in bytes.into_iter().enumerate() {
        if index == GENERATION3D_MOUNTED_PREFIX.len() {
            let before = session.progress().expect("P3 source exists after discriminator");
            assert_eq!(session.admit_byte(byte), Err(byte));
            assert_eq!(session.progress(), Some(before));
        }
        admit(&mut bank, &mut session, byte);
    }
    session.seal().expect("exact snapshot seal");
    let mut ready = false;
    for _ in 0..1_000_000 {
        if let Some(exact) = session.next_retained_allocation_bytes().expect("P3 retained allocation query") {
            assert!(funded(&mut bank, |effect| session.reserve_retained_allocation(exact, effect)).expect("P3 retained allocation grant").progressed);
            continue;
        }
        if session.grant().expect("one retained snapshot grant") {
            ready = true;
            break;
        }
    }
    assert!(ready, "P3 retained canonical route must converge");
    let actual = session.take().expect("typed snapshot handoff");
    assert_eq!(actual.host_snapshot.synapses.len(), expected.host_snapshot.synapses.len(), "typed synapse owner must retain the exact row census");
    assert_eq!(actual.host_snapshot.synapses.last(), expected.host_snapshot.synapses.last(), "typed synapse owner must retain the exact non-empty appended row");
    assert_eq!(synapse_digest(actual.host_snapshot.synapses.last().expect("typed retained synapse")), synapse_digest(expected.host_snapshot.synapses.last().expect("expected retained synapse")));
    assert_eq!(actual.host_snapshot.layout, expected.host_snapshot.layout, "typed layout owner must retain the semantically attached widget positions");
    assert_eq!(actual, expected, "all typed snapshot owners must round-trip exactly");
    close(&mut bank, &mut session);
    actual.retire_cold();
    expected.retire_cold();
}

#[test]
fn p2d2_is_rejected_before_semantic_allocation() {
    let mut bank = semio_framework_value_testing_admission::stocked_bank();
    let mut session = generation3d_mounted_pack_session(8, 8).expect("P3 hostile discriminator preflight");
    session.admit_byte(b'P').expect("shared first discriminator byte");
    assert!(!session.semantic_allocated());
    assert_eq!(session.admit_byte(b'2'), Err(b'2'));
    assert!(!session.semantic_allocated());
    close(&mut bank, &mut session);
}
