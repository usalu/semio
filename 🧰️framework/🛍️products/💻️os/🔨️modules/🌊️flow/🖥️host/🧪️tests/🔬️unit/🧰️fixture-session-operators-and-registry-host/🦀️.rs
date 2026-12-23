/// 🧰️ Fixture session, operators and registry host: the session grant and fixture drain helpers, the preview phase projection law, the fixture operator and dispatch observer, the registry host and the math bridge.

include!("📦️session-support.rs");
fn drain_fixture_cancellation(session:&mut FlowEvalSession){
    for _ in 0..1_000_000{if session.preview_cancellation_terminal_is_empty(){return}funded(FIXTURE_SESSION_GRANT,|effect|session.preview_cancellation_step(effect)).unwrap();}
    panic!("original fixture cancellation stalled");
}
#[test]
fn original_preview_cancel_reserves_a_queue_slot_for_a_displaced_root() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧹️retirement/🧪️tests/🧫️fixtures/🎟️session-source/🔣️.json")).unwrap();
    let source = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "large").unwrap();
    for copy in fixture["copyBudgets"].as_array().unwrap() {
        let copy = copy.as_u64().unwrap() as usize;
        let mut session = FlowEvalSession::new();
        session.painted_eval_json = source["text"].as_str().unwrap().repeat(source["repeat"].as_u64().unwrap() as usize);
        assert_eq!(session.painted_eval_json.len(), source["utf8Bytes"].as_u64().unwrap() as usize);
        let reset = funded(FIXTURE_SESSION_GRANT, |effect| session.set_eval_json(&mut None, effect)).unwrap();
        assert!(reset.is_some());
        assert!(session.next_retirement_admission_demands().is_err());
        session.cancel_preview_evaluation("preview-1", FIXTURE_SESSION_GRANT).unwrap();
        assert!(!session.resume_preview_evaluation());
        for _ in 0..100_000 {
            if session.preview_cancellation_terminal_is_empty() {
                break;
            }
            let demand = session.next_preview_cancellation_demands(copy).unwrap();
            let grant = RetainedCloneGrant {
                maximum_items: 1,
                maximum_copy_bytes: copy.max(demand.copy_bytes),
                maximum_capacity_bytes: demand.capacity_bytes,
                maximum_release_bytes: demand.release_bytes,
                maximum_depth: demand.depth,
            };
            let step = funded(grant, |effect| session.preview_cancellation_step(effect)).unwrap();
            assert!(step.progress().fits(grant));
        }
        assert!(session.preview_cancellation_terminal_is_empty());
        assert!(session.retirement_is_empty());
        assert!(session.resume_preview_evaluation());
        session.retire_cold();
    }
}

fn capture_fixture_baseline(session:&mut FlowEvalSession,host:&FlowHost){
    funded(FIXTURE_SESSION_GRANT,|effect|session.capture_baseline_from(host,effect)).unwrap();
    if !session.baseline_capture_terminal_is_empty(){
        assert!(session.geometry_port.is_none());session.begin_retain_preview_meshes(Vec::new()).unwrap();
        for _ in 0..1_000_000{if session.preview_retention_terminal_is_empty(){return}funded(FIXTURE_SESSION_GRANT,|effect|session.retain_preview_meshes_step(effect)).unwrap();}
        panic!("original empty fixture membership stalled");
    }
}



#[test]
fn retained_preview_phase_projection_preserves_original_status_and_cancellation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/⏱️cold-preview/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let phase = row["phase"].as_str().unwrap();
        let envelope = serde_json::to_string(row).unwrap();
        let independent: serde_json::Value = serde_json::from_str(&envelope).unwrap();
        let mut session = FlowEvalSession::new();
    prepare_fixture_window(&mut session);
        assert!(session.note_pending_tessellate(7, "cold-preview".into(), 0.05));
        session.tessellate_progress_by_hash.insert(7,PreviewTessellateProgress{phase:PreviewTessellatePhase::from_tag(phase),units_done:independent["unitsDone"].as_u64().unwrap(),units_total:independent["unitsTotal"].as_u64().unwrap(),..Default::default()});
        let status = session.preview_tessellate_status();
        let labels = status.phase.labels();
        session.retire_cold();
        assert_eq!(status.phase.tag(), independent["phase"].as_str().unwrap(), "{phase}");
        assert_eq!(status.phase.is_cancellable(), independent["cancellable"].as_bool().unwrap(), "{phase}");
        assert_eq!(status.units_done as u64, independent["unitsDone"].as_u64().unwrap());
        assert_eq!(status.units_total as u64, independent["unitsTotal"].as_u64().unwrap());
        assert!(!labels.0.is_empty() && !labels.1.is_empty());
    }
}

#[test]
fn tessellation_failure_is_not_masked_by_other_progress() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/⏱️cold-preview/📐️phase-precedence.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut session = FlowEvalSession::new();
        for (index, phase) in row["phases"].as_array().unwrap().iter().enumerate() {
            session.tessellate_progress_by_hash.insert(index as u64, PreviewTessellateProgress { phase: PreviewTessellatePhase::from_tag(phase.as_str().unwrap()), ..Default::default() });
        }
        if row["pending"].as_bool() == Some(true) { assert!(session.note_pending_tessellate(100, "pending".into(), 0.05)); }
        let status = session.preview_tessellate_status();
        session.retire_cold();
        assert_eq!(status.phase.tag(), row["expected"].as_str().unwrap());
    }
}

#[test]
fn tree_from_dag_builds_neurons_and_synapses() {
    let nodes = vec![WireNode { id: "a".into(), kind: "primitive.number".into(), port: None, properties: PropertyBag::new() }, WireNode { id: "b".into(), kind: "math.add".into(), port: None, properties: PropertyBag::new() }];
    let edges = vec![WireEdge { from: "a".into(), from_port: "number".into(), to: "b".into(), to_port: "a".into(), directed: true, properties: PropertyBag::new() }];
    let tree = FlowHost::tree_from_dag(&nodes, &edges);
    assert_eq!(tree.neurons.len(), 2);
    assert_eq!(tree.synapses.len(), 1);
}

include!("📦️registry-support.rs");
//#region 🔌️PortSides
//#endregion 🔌️PortSides
