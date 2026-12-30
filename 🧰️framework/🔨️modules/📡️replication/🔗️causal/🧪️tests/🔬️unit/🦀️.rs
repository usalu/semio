use super::*;
use crate::binary::*;

#[path = "🦀️actor-precedence.rs"]
mod actor_precedence;

#[path = "fixture.rs"]
mod fixture;
use fixture::*;

#[path = "🦀️index.rs"]
mod index_laws;

fn take_applied(dag: &mut MutationDag) -> Vec<MutationEnvelope> {
    let mut envelopes = Vec::new();
    loop {
        match dag.take_next_applied() {
            MutationDagAppliedStep::Envelope(envelope) => envelopes.push(envelope),
            MutationDagAppliedStep::SeededIdentity => {}
            MutationDagAppliedStep::Complete => return envelopes,
        }
    }
}

fn retire_dag_shell(dag: &mut MutationDag) {
    while dag.take_one_close_owner().is_some() {}
    assert!(dag.terminal_is_empty());
}
//#endregion 🧸️Fixtures

#[test]
fn causal_add_fixture_has_exact_required_descriptor() {
    use semio_framework_replication_mutation::Mutation;
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧬️mutations/➕️causal-add/🧪️descriptor/🔣️.json")).unwrap();
    assert_eq!(CAUSAL_ADD_DESCRIPTOR.validate(), Ok(()));
    assert_eq!(CausalAddOp::DESCRIPTORS.len(), 1);
    assert_eq!(serde_json::Value::from(semio_framework_value::ToValue::to_value(CausalAddOp { delta: -7 }.descriptor())), expected);
}

//#region 🔖️Envelope
#[test]
fn operation_envelope_binary_round_trips() {
    let envelope = sample_envelope("operation-1", vec!["operation-0"]);
    let mut out = Vec::new();
    encode_envelope(&envelope, &mut out);
    let mut pos = 0;
    let round_tripped = decode_envelope(&out, &mut pos).expect("decode");
    assert_eq!(round_tripped, envelope);
}
//#endregion 🔖️Envelope

//#region 🔖️MutationDag
#[test]
fn inserts_pending_until_dependencies_arrive() {
    let mut dag = MutationDag::new();
    assert_eq!(dag.insert(sample_envelope("operation-2", vec!["operation-1"])).unwrap(), InsertResult::Pending);
    assert_eq!(dag.insert(sample_envelope("operation-1", vec![])).unwrap(), InsertResult::Applied);
    assert_eq!(dag.applied.len(), 2);
    retire_dag_shell(&mut dag);
}

#[test]
fn drains_applied_envelopes_in_causal_order() {
    let mut dag = MutationDag::new();
    dag.insert(sample_envelope("operation-2", vec!["operation-1"])).unwrap();
    dag.insert(sample_envelope("operation-1", vec![])).unwrap();
    let drained = take_applied(&mut dag);
    assert_eq!(drained.iter().map(|envelope| envelope.mutation_id.0.clone()).collect::<Vec<_>>(), vec!["operation-1".to_string(), "operation-2".to_string()]);
    assert!(take_applied(&mut dag).is_empty(), "second drain yields nothing new");
    dag.insert(sample_envelope("operation-3", vec![])).unwrap();
    let drained = take_applied(&mut dag);
    assert_eq!(drained.len(), 1);
    assert_eq!(drained[0].mutation_id.0, "operation-3");
    retire_dag_shell(&mut dag);
}

#[test]
fn insert_duplicate_pending_operation_id_errors() {
    let mut dag = MutationDag::new();
    dag.insert(sample_envelope("operation-2", vec!["operation-1"])).unwrap();
    let err = dag.insert(sample_envelope("operation-2", vec!["operation-1"])).unwrap_err();
    assert_eq!(err.error, MutationDagError::Duplicate);
    assert_eq!(err.envelope.mutation_id.0, "operation-2");
    retire_dag_shell(&mut dag);
}

#[test]
fn insert_already_applied_operation_returns_already_applied_without_erroring() {
    let mut dag = MutationDag::new();
    dag.insert(sample_envelope("operation-1", vec![])).unwrap();
    let result = dag.insert(sample_envelope("operation-1", vec![])).unwrap();
    assert!(matches!(result, InsertResult::AlreadyApplied(envelope) if envelope.mutation_id.0 == "operation-1"));
    retire_dag_shell(&mut dag);
}

#[test]
fn seed_applied_unblocks_pending_envelopes_that_reference_out_of_band_deps() {
    let mut dag = MutationDag::new();
    assert_eq!(dag.insert(sample_envelope("operation-2", vec!["operation-1"])).unwrap(), InsertResult::Pending);
    assert!(dag.ready_identity_at(0).is_none(), "dependency is not yet known to this dag");
    dag.seed_applied(semio_framework_replication_ids::MutationId("operation-1".to_string())).unwrap();
    assert_eq!(dag.ready_identity_at(0), Some("operation-2"));
    retire_dag_shell(&mut dag);
}

#[test]
fn duplicate_seed_returns_the_exact_unadopted_identity_owner() {
    let mut dag = MutationDag::new();
    dag.seed_applied(semio_framework_replication_ids::MutationId("operation-1".to_string())).unwrap();
    let rejected = dag.seed_applied(semio_framework_replication_ids::MutationId("operation-1".to_string())).expect_err("duplicate seed must not consume its exact owner");
    assert_eq!(rejected.error, MutationDagError::Duplicate);
    assert_eq!(rejected.mutation_id.0, "operation-1");
    retire_dag_shell(&mut dag);
}

#[test]
fn fixed_slot_free_ring_reuses_generation_without_reordering_live_owners() {
    let mut slots = MutationDagFixedSlots::new();
    slots.push("first".to_string()).unwrap();
    slots.push("second".to_string()).unwrap();
    let first_slot = usize::from(slots.head);
    let first_generation = slots.generations[first_slot];
    assert_eq!(slots.swap_remove(0).as_deref(), Some("first"));
    slots.push("third".to_string()).unwrap();
    assert_eq!(usize::from(slots.tail), first_slot, "LIFO free ring reuses the exact detached slot");
    assert_ne!(slots.generations[first_slot], first_generation, "reused slot advances its ABA generation");
    assert_eq!(slots.iter().map(String::as_str).collect::<Vec<_>>(), vec!["second", "third"], "live traversal remains deterministic insertion order");
    assert_eq!(slots.pop().as_deref(), Some("third"));
    assert_eq!(slots.pop().as_deref(), Some("second"));
    assert!(slots.is_empty());
}

#[test]
fn history_identities_admission_and_fill_follow_the_neutral_table() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️history-room/🔣️.json")).expect("history room table");
    let history = MutationDag::empty();
    assert_eq!(table["capacity"].as_u64(), Some(MUTATION_DAG_CAPACITY as u64));
    assert_eq!(table["reserve"].as_u64(), Some(history.history_verb_reserve() as u64));
    let number = |value: &serde_json::Value| value.as_u64().expect("count") as usize;
    for case in table["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let edits = case["edits"].as_array().expect("edits").iter().flat_map(|run| std::iter::repeat_n(number(&run["operations"]), number(&run["count"])));
        let held = MutationDag::history_identities(edits, number(&case["transitions"]));
        assert_eq!(held, number(&case["identities"]), "{name}");
        assert_eq!(history.admits_identities(held, number(&case["more"]), number(&case["reserve"])), case["admitted"].as_bool().expect("admitted"), "{name}");
        assert_eq!(history.history_fill_percent(held) as usize, number(&case["percent"]), "{name}");
    }
}

#[test]
fn opdagerror_display_is_non_empty() {
    assert!(!MutationDagError::Duplicate.to_string().is_empty());
}

#[test]
fn fixed_causal_authority_rejects_capacity_plus_one_with_exact_identity_and_closes_one_owner_at_a_time() {
    let mut dag = MutationDag::new();
    for index in 0..MUTATION_DAG_CAPACITY {
        dag.seed_applied(semio_framework_replication_ids::MutationId(format!("seed-{index:04}"))).expect("exact fixed capacity is admitted");
    }
    let rejected = dag.seed_applied(semio_framework_replication_ids::MutationId("capacity-plus-one".into())).expect_err("capacity plus one must retain its exact identity owner");
    assert_eq!(rejected.error, MutationDagError::Capacity);
    assert_eq!(rejected.mutation_id.0, "capacity-plus-one");
    let mut released = 0;
    while let Some(owner) = dag.take_one_close_owner() {
        assert!(matches!(owner, MutationDagCloseOwner::Identity(_)));
        released += 1;
    }
    assert_eq!(released, MUTATION_DAG_CAPACITY);
    assert!(dag.terminal_is_empty());
}

#[test]
fn causal_insert_rejects_oversized_identity_without_losing_the_envelope_owner() {
    let mut dag = MutationDag::new();
    let envelope = sample_envelope(&"x".repeat(MUTATION_DAG_IDENTIFIER_BYTES + 1), vec![]);
    let rejected = dag.insert(envelope).expect_err("oversized identity is rejected before fixed-slot adoption");
    assert_eq!(rejected.error, MutationDagError::IdentifierTooLong);
    assert_eq!(rejected.envelope.mutation_id.0.len(), MUTATION_DAG_IDENTIFIER_BYTES + 1);
    assert!(dag.terminal_is_empty());
}

//#region 🏃️quick
mod quick {
    use super::*;

    /// 🔁️ Diamond DAG (A none; B,C dep A; D dep B,C) inserted in every hand-picked
    /// topological order converges to the same final applied set and drained envelope count —
    /// the "permutation-convergence" law the amendment's testing note asks for at the `quick`
    /// tier. In a true topological order every dependency is already `applied` when its dependent arrives.
    fn diamond(id_a: &str, id_b: &str, id_c: &str, id_d: &str) -> [(&'static str, MutationEnvelope); 4] {
        [("a", sample_envelope(id_a, vec![])), ("b", sample_envelope(id_b, vec![id_a])), ("c", sample_envelope(id_c, vec![id_a])), ("d", sample_envelope(id_d, vec![id_b, id_c]))]
    }

    fn assert_converges(order: [&str; 4]) {
        let nodes = diamond("A", "B", "C", "D");
        let mut dag = MutationDag::new();
        for label in order {
            let (_, envelope) = nodes.iter().find(|(l, _)| *l == label).expect("known label").clone();
            let result = dag.insert(envelope).expect("insert never duplicates in a fresh dag");
            assert_eq!(result, InsertResult::Applied, "insertion order {order:?} must stay fully topological");
        }
        let drained = take_applied(&mut dag);
        let mut ids: Vec<String> = drained.iter().map(|e| e.mutation_id.0.clone()).collect();
        ids.sort();
        assert_eq!(ids, vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()]);
        retire_dag_shell(&mut dag);
    }

    /// ⛓️ A chain whose middle arrives first (b, c, a) stays in causal order: c names b, which is buffered but still waits
    /// for a, so c waits too, and a's arrival releases b and then c. Taking a merely buffered dependency for a met one
    /// applied c before b — a `Branch` folded before the `Commit` it names.
    #[test]
    fn a_dependency_that_is_buffered_but_pending_keeps_its_dependent_pending() {
        let mut dag = MutationDag::new();
        assert_eq!(dag.insert(sample_envelope("b", vec!["a"])).unwrap(), InsertResult::Pending);
        assert_eq!(dag.insert(sample_envelope("c", vec!["b"])).unwrap(), InsertResult::Pending);
        assert_eq!(dag.insert(sample_envelope("a", vec![])).unwrap(), InsertResult::Applied);
        let drained: Vec<String> = take_applied(&mut dag).into_iter().map(|envelope| envelope.mutation_id.0).collect();
        assert_eq!(drained, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        retire_dag_shell(&mut dag);
    }

    #[test]
    fn topological_order_a_b_c_d_converges() {
        assert_converges(["a", "b", "c", "d"]);
    }

    #[test]
    fn topological_order_a_c_b_d_converges() {
        assert_converges(["a", "c", "b", "d"]);
    }

    #[test]
    fn topological_order_a_b_d_c_is_rejected_as_non_topological() {
        let nodes = diamond("A", "B", "C", "D");
        let mut dag = MutationDag::new();
        for label in ["a", "b", "d"] {
            let (_, envelope) = nodes.iter().find(|(l, _)| *l == label).expect("known label").clone();
            let result = dag.insert(envelope).unwrap();
            if label == "d" {
                assert_eq!(result, InsertResult::Pending, "d must not apply before its dependency c arrives");
            }
        }
        dag.insert(nodes.into_iter().find(|(l, _)| *l == "c").unwrap().1).unwrap();
        let mut ids: Vec<String> = dag.applied.iter().cloned().collect();
        ids.sort();
        assert_eq!(ids, vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()], "once c arrives, d converges too");
        retire_dag_shell(&mut dag);
    }
}
//#endregion 🏃️quick
//#endregion 🔖️MutationDag

#[test]
fn causal_empty_fixed_slots_keep_each_allocation_under_declared_admission(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../../📦️slots/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let (dag,requested)=semio_framework_trace_memory_testing::observe(MutationDag::new);
    assert!(dag.terminal_is_empty());assert!(requested>0);
    let original=std::mem::size_of_val(&*dag.envelopes.slots);
    assert!(original<=law["admissionBytes"].as_u64().unwrap() as usize,"empty causal payload allocation {original} exceeds original admission");
    let (_,birth,freed)=semio_framework_trace_memory_testing::observe_backing(||drop(dag));
    assert_eq!(birth,0);assert_eq!(freed,requested);
}

#[test]
fn causal_backing_retirement_preserves_exact_slots_and_funds_one_indivisible_allocation(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../../📦️slots/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in law["cases"].as_array().unwrap(){
        let count=case["occupied"].as_u64().unwrap() as usize;
        let(mut dag,birth)=semio_framework_trace_memory_testing::observe(MutationDag::new);
        assert!(birth>0);assert_eq!(dag.resident_pages(),0);assert!(!dag.backing_is_empty());
        let(_,_)=semio_framework_trace_memory_testing::observe(||{for i in 0..count { dag.seed_applied(semio_framework_replication_ids::MutationId(format!("source-{i}"))).unwrap(); }});
        let birth=birth+dag.resident_pages()*std::mem::size_of::<[std::mem::MaybeUninit<String>;64]>();assert_eq!(dag.resident_pages(),count.div_ceil(law["pageSlots"].as_u64().unwrap() as usize));
        let pointers=dag.applied.iter().map(|id|id.as_ptr()).collect::<Vec<_>>();
        let(result,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.close_backing_step(1,262144));
        if count>0 { assert_eq!(result,(0,0,false));assert_eq!((requested,released),(0,0));assert_eq!(dag.applied.iter().map(|id|id.as_ptr()).collect::<Vec<_>>(),pointers); }
        let mut identities=0;while let Some(owner)=dag.take_one_close_owner(){match owner{MutationDagCloseOwner::Identity(id)=>{assert!(pointers.contains(&id.as_ptr()));identities+=1;drop(id);},MutationDagCloseOwner::Envelope(_)=>panic!("seed-only law")}}
        assert_eq!(identities,count);assert!(dag.terminal_is_empty());assert!(!dag.backing_is_empty());
        let mut freed=if count==0 { result.1 } else { 0 };let mut turns=0;
        while !dag.backing_is_empty(){assert!(turns<law["maximumCloseTurns"].as_u64().unwrap()as usize);let query=dag.next_backing_release_byte_demand();assert!(query<=law["admissionBytes"].as_u64().unwrap() as usize);
            for(items,bytes)in [(0,query),(1,query.saturating_sub(1))]{let(step,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.close_backing_step(items,bytes));assert_eq!(step,(0,0,false));assert_eq!((requested,released),(0,0));assert_eq!(dag.next_backing_release_byte_demand(),query);}
            let(step,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.close_backing_step(1,query));assert_eq!(requested,0);assert_eq!(released,query);assert_eq!(step.0,1);assert_eq!(step.1,released);freed+=released;turns+=1;
        }
        assert_eq!(freed,birth);assert_eq!(dag.next_backing_release_byte_demand(),0);let(_,requested,released)=semio_framework_trace_memory_testing::observe_backing(||drop(dag));assert_eq!((requested,released),(0,0));
    }
}

#[test]
fn causal_small_dag_holds_one_page_per_used_table_and_releases_exactly_the_allocated_pages(){
    let(mut dag,birth)=semio_framework_trace_memory_testing::observe(MutationDag::new);
    assert_eq!(dag.resident_pages(),0);assert!(birth<1<<20,"an empty DAG owns metadata only, not {birth} bytes");
    let page=std::mem::size_of::<[std::mem::MaybeUninit<String>;64]>();
    let quote=dag.original_seed_page_demands();assert_eq!(quote.capacity_bytes,page);
    let(_,born)=semio_framework_trace_memory_testing::observe(||dag.seed_applied(semio_framework_replication_ids::MutationId("a".into())).unwrap());
    assert_eq!(born,"a".len()+page);assert_eq!(dag.resident_pages(),1);assert_eq!(dag.original_seed_page_demands().capacity_bytes,0);
    let(_,again)=semio_framework_trace_memory_testing::observe(||dag.seed_applied(semio_framework_replication_ids::MutationId("b".into())).unwrap());
    assert_eq!(again,"b".len());assert_eq!(dag.resident_pages(),1);
    while let Some(owner)=dag.take_one_close_owner(){match owner{MutationDagCloseOwner::Identity(id)=>drop(id),MutationDagCloseOwner::Envelope(_)=>panic!("seed-only")}}
    let mut pages=0;let mut freed=0;
    while !dag.backing_is_empty(){let demand=dag.next_backing_release_byte_demand();if demand==page{pages+=1}let(step,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.close_backing_step(1,demand));assert_eq!((requested,released,step.1),(0,demand,demand));freed+=released;}
    assert_eq!(pages,1,"release demand names exactly the one allocated page");assert_eq!(freed,birth+page);
}

#[test]
fn causal_empty_shell_has_no_physical_birth_or_terminal_release() {
    let (mut empty, requested, released) = semio_framework_trace_memory_testing::observe_backing(MutationDag::empty);
    assert_eq!((requested, released), (0, 0));
    assert!(empty.terminal_is_empty() && empty.backing_is_empty());
    assert_eq!(empty.next_backing_release_byte_demand(), 0);
    assert!(empty.take_one_close_owner().is_none());
    let (step, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| empty.close_backing_step(0, 0));
    assert_eq!(step, (0, 0, true));
    assert_eq!((requested, released), (0, 0));
    let (_, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| drop(empty));
    assert_eq!((requested, released), (0, 0));
}

#[test]
fn causal_original_backing_birth_and_every_cancelled_prefix_match_physical_receipts(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../📦️slots/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let(reference,reference_bytes)=semio_framework_trace_memory_testing::observe(MutationDag::new);drop(reference);
 for cutoff in [0,1,2,65,130,260,usize::MAX]{let mut dag=MutationDag::empty();let mut born=0;let mut turns=0;while dag.backing_admission_demands().capacity_bytes!=0&&turns<cutoff{let d=dag.backing_admission_demands();assert!(d.capacity_bytes<=law["admissionBytes"].as_u64().unwrap()as usize);let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};for axis in 0..3{let mut denied=grant;match axis{0=>denied.maximum_items=0,1=>denied.maximum_capacity_bytes-=1,_=>denied.maximum_depth=0};let(progress,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.admit_backing_step(denied));assert_eq!(progress,Default::default());assert_eq!((requested,released),(0,0));assert_eq!(dag.backing_admission_demands(),d);}let(progress,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.admit_backing_step(grant));assert_eq!(requested,d.capacity_bytes);assert_eq!(requested,progress.retained_capacity_bytes);assert_eq!(released,0);born+=requested;turns+=1;}
 if cutoff==usize::MAX{assert_eq!(born,reference_bytes);}let mut freed=0;while !dag.backing_is_empty(){let d=dag.next_backing_release_byte_demand();let(step,requested,released)=semio_framework_trace_memory_testing::observe_backing(||dag.close_backing_step(1,d));assert_eq!(requested,0);assert_eq!(released,d);assert_eq!(step.1,d);freed+=released;}assert_eq!(born,freed);}
}

#[test]
fn settled_duplicate_readiness_obeys_fixture_and_fuel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../duplicate-readiness.json")).unwrap();
    let mut dag = MutationDag::new();
    dag.seed_applied(semio_framework_replication_ids::MutationId("accepted".into())).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let quote = MutationDag::duplicate_readiness_work();
        assert_eq!(dag.duplicate_readiness(id, quote - 1).result.unwrap(), None);
        assert_eq!(dag.duplicate_readiness(id, quote).result.unwrap(), Some(case["ready"].as_bool().unwrap()));
    }
    dag.insert(sample_envelope("pending", vec!["missing"])).unwrap();
    assert!(dag.duplicate_readiness("accepted", MutationDag::duplicate_readiness_work()).result.is_err());
    retire_dag_shell(&mut dag);
}

#[test]
fn duplicate_readiness_refuses_a_live_original_seed() {
    let mut dag = MutationDag::new();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 };
    let mut seed = Some(dag.admit_original_seeds(grant).unwrap().unwrap().0);
    assert!(dag.duplicate_readiness("accepted", MutationDag::duplicate_readiness_work()).result.is_err());
    assert!(dag.abort_original_seed_step(&mut seed, grant).unwrap().unwrap().0.is_none());
    assert_eq!(dag.duplicate_readiness("accepted", MutationDag::duplicate_readiness_work()).result.unwrap(), Some(false));
    retire_dag_shell(&mut dag);
}
