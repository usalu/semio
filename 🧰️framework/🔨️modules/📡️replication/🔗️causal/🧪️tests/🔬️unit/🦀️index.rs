//! 🗂️ The sorted-slot search answers exactly as a walk over the slots does, on random causal graphs: duplicates, missing
//! parents and any arrival order. The ignored measurement prints what seeding and one more identity cost.
use super::super::*;
use super::fixture::*;

fn next(state: &mut u64, bound: u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*state >> 33) % bound
}

fn walk_applied(dag: &MutationDag, id: &str) -> bool {
    dag.applied.iter().any(|applied| applied == id)
}

fn assert_sorted<T: MutationDagKeyed>(slots: &MutationDagFixedSlots<T>) {
    let mut walked: Vec<&str> = slots.iter().map(MutationDagKeyed::key).collect();
    walked.sort_unstable();
    let ordered: Vec<&str> = slots.order[..slots.len].iter().map(|&slot| slots.value(slot).key()).collect();
    assert_eq!(ordered, walked);
    for key in walked {
        assert_eq!(slots.find(key).map(|slot| slots.value(slot).key()), Some(key));
    }
    assert!(slots.find("absent").is_none());
}

fn retire(dag: &mut MutationDag) {
    while dag.take_one_close_owner().is_some() {}
    assert!(dag.terminal_is_empty());
}

#[test]
fn search_and_walk_agree_on_random_graphs() {
    for seed in 0..200_u64 {
        let mut state = seed + 1;
        let mut dag = MutationDag::new();
        for _ in 0..120 {
            let id = format!("op-{}", next(&mut state, 60));
            let applied = walk_applied(&dag, &id);
            let held = dag.envelopes.iter().any(|envelope| envelope.mutation_id.0 == id);
            match next(&mut state, 4) {
                0 => assert_eq!(dag.seed_applied(semio_framework_replication_ids::MutationId(id.clone())).is_err(), applied),
                1 => {
                    dag.forget_applied(&id);
                    assert!(!walk_applied(&dag, &id));
                }
                2 => {
                    dag.take_next_applied();
                }
                _ => {
                    let parent = format!("op-{}", next(&mut state, 70));
                    let waiting = !walk_applied(&dag, &parent);
                    match dag.insert(sample_envelope(&id, vec![parent.as_str()])) {
                        Ok(InsertResult::AlreadyApplied(_)) => assert!(applied),
                        Ok(InsertResult::Pending) => assert!(!applied && !held && waiting),
                        Ok(InsertResult::Applied) => assert!(!applied && !held && !waiting),
                        Err(rejected) => assert!(rejected.error == MutationDagError::Duplicate && held && !applied),
                    }
                }
            }
            assert_sorted(&dag.applied);
            assert_sorted(&dag.pending);
            assert_sorted(&dag.envelopes);
        }
        retire(&mut dag);
    }
}

#[test]
#[ignore = "measurement, run with --ignored --nocapture"]
fn measure_seeding_and_one_more_identity() {
    for size in [100_usize, 1_000, 8_000, 32_000, 65_000] {
        if size + 100 > MUTATION_DAG_CAPACITY {
            continue;
        }
        let mut dag = MutationDag::new();
        let started = std::time::Instant::now();
        for at in 0..size {
            dag.seed_applied(semio_framework_replication_ids::MutationId(format!("edit-actor-{:016x}", at.wrapping_mul(2654435761)))).expect("room");
        }
        let seeded = started.elapsed();
        let started = std::time::Instant::now();
        for at in size..size + 100 {
            dag.seed_applied(semio_framework_replication_ids::MutationId(format!("edit-actor-{:016x}", at.wrapping_mul(2654435761)))).expect("room");
        }
        eprintln!("{size} identities: seeded in {seeded:?}, one more in {:?}, backing {} pages", started.elapsed() / 100, dag.resident_pages());
        retire(&mut dag);
    }
}
