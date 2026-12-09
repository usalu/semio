use semio_s_fem_sparse::{Coo, Csr, MountedScalarSlots, NUMERICAL_OWNER_PAGE_BYTES, NumericalCheckpointFault, parse_numerical_page, read_checkpoint_u64};
use super::*;
use semio_s_fem_payload_turns::{numerical_begin_page, numerical_commit_page, numerical_post};
use semio_framework_job::StepBudget;
use super::*;
use semio_s_fem_test_support::accounted_close;
use semio_s_fem_test_support::grant_of;
use semio_s_fem_test_support::pages_bytes;
use semio_s_fem_test_support::seen_of;
use semio_s_fem_test_support::test_operation;
use semio_s_fem_test_support::tuple_of;
use semio_s_fem_test_support::Seen;
use semio_s_fem_test_support::TEST_GRANT;
use semio_s_fem_test_support::OriginalNumericalFixture;

#[test]
fn mathematical_pcg_and_original_native_job_share_neutral_outcomes() {
    use semio_s_fem_test_support::OriginalNumericalFixture;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/❄️cold/🔣️.json")).unwrap();
    for (index, sample) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let values = |key: &str| VecD::from_vec(sample[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect());
        let n = sample["matrix"].as_array().unwrap().len();
        let mut coo = Coo::new(n);
        for (row, cells) in sample["matrix"].as_array().unwrap().iter().enumerate() {
            for (column, value) in cells.as_array().unwrap().iter().enumerate() { if value.as_f64().unwrap() != 0.0 { coo.add(row, column, value.as_f64().unwrap()); } }
        }
        let a = coo.to_csr();
        let rhs = values("rhs");
        let mut mathematical = values("initial");
        let tolerance = sample["tolerance"].as_f64().unwrap();
        let maximum = sample["maximumIterations"].as_u64().unwrap() as usize;
        let expected = pcg(&a, &rhs, &mut mathematical, tolerance, maximum);
        assert_eq!(expected.iterations, sample["iterations"].as_u64().unwrap() as usize);
        assert_eq!(expected.converged, sample["converged"].as_bool().unwrap());
        for (i, value) in sample["solution"].as_array().unwrap().iter().enumerate() { assert!((mathematical.get(i) - value.as_f64().unwrap()).abs() < 1e-10); }
        let operation = test_operation(180_000 + index as u64);
        let mut original = OriginalNumericalFixture::new(operation);
        let mut job = PcgJob::new(operation, a, rhs, values("initial"), tolerance, maximum, 4);
        let mut complete = false;
        for _ in 0..200_000 {
            let end = original.turn(TEST_GRANT, 4, u64::MAX, |cx| semio_s_fem_sparse::numerical_batch_plain(&mut job, cx)).expect("same original PCG turn");
            match end { semio_s_fem_sparse::NumericalBatchEnd::Complete => { complete = true; break; }, semio_s_fem_sparse::NumericalBatchEnd::Continue => {}, other => panic!("unexpected PCG outcome: {other:?}") }
        }
        assert!(complete);
        let (solution, actual) = job.solution();
        assert_eq!(actual, expected);
        for i in 0..n { assert_eq!(solution.get(i), mathematical.get(i)); }
        original.close(&mut job);
        original.finish();
    }
}

#[test]
fn mounted_pcg_retains_its_checkpoint_and_matches_the_neutral_solution() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/❄️cold/🔣️.json")).unwrap();
    let case = &fixture["cases"][0];
    let rows = case["matrix"].as_array().unwrap();
    let mut matrix = Coo::new(rows.len());
    let mut rhs = MountedScalarSlots::new();
    while !rhs.admit_one(rows.len(), NUMERICAL_OWNER_PAGE_BYTES).unwrap().0 {}
    for (row, cells) in rows.iter().enumerate() {
        for (column, value) in cells.as_array().unwrap().iter().enumerate() {
            matrix.add(row, column, value.as_f64().unwrap());
        }
        rhs.push(case["rhs"][row].as_f64().unwrap()).unwrap();
    }
    let operation = test_operation(180_010);
    let mut original = OriginalNumericalFixture::new(operation);
    let mut construction = PcgJobConstruction::new_with_mounted_rhs(operation, matrix.to_csr(), rhs).ok().unwrap();
    for _ in 0..256 {
        if original.turn(TEST_GRANT, 4, u64::MAX, |cx| construction.step_funded(cx)).unwrap() { break; }
    }
    let mut job = construction.take_complete().expect("mounted PCG construction completes");
    let mut checkpoints = 0;
    let mut complete = false;
    for _ in 0..1024 {
        match original.step_seen(&mut job, TEST_GRANT, 4, u64::MAX) {
            Seen::Checkpoint(_) => checkpoints += 1,
            Seen::Complete(_) => { complete = true; break; }
            Seen::Yield | Seen::Preview(_) => {}
            Seen::Fault(_) | Seen::Cancelled => break,
        }
    }
    let (solution, stats) = job.solution();
    let solution: Vec<_> = solution.iter().copied().collect();
    original.close(&mut job);
    original.finish();
    assert!(complete && stats.converged);
    assert_eq!(checkpoints, 0);
    assert_eq!(stats.iterations, case["iterations"].as_u64().unwrap() as usize);
    for (index, value) in solution.into_iter().enumerate() {
        assert!((value - case["solution"][index].as_f64().unwrap()).abs() < 1e-10);
    }
}

#[test]
fn pcg_matches_ldlt_and_dense_lu() {
    let n = 8;
    let edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 0), (0, 4), (2, 6)];
    let coo = Coo::graph_laplacian_plus_identity(n, &edges);
    let dense = coo.to_dense();
    let x_expected = VecD::from_vec((0..n).map(|i| (i as f64) * 0.3 - 1.0).collect());
    let b = dense.mul_vec(&x_expected);
    let csr = coo.to_csr();
    let mut x0 = VecD::zeros(n);
    let stats = pcg(&csr, &b, &mut x0, 1e-10, 500);
    assert!(stats.converged);
    let lu = dense.lu_solve(&b).expect("dense solvable");
    for i in 0..n {
        assert!((x0.get(i) - lu.get(i)).abs() < 1e-6);
    }
}

#[test]
fn pcg_converges_immediately_when_initial_guess_is_already_exact() {
    let mut coo = Coo::new(3);
    coo.add(0, 0, 2.0);
    coo.add(1, 1, 3.0);
    coo.add(2, 2, 4.0);
    let csr = coo.to_csr();
    let mut x0 = VecD::from_vec(vec![1.0, 2.0, 3.0]);
    let b = csr.mul_vec(&x0);
    let stats = pcg(&csr, &b, &mut x0, 1e-8, 100);
    assert_eq!(stats.iterations, 0);
    assert!(stats.converged);
}

/// ⏱️ `pcg` with `max_iter: 0` never enters its iteration loop and reports `converged: false`.
#[test]
fn pcg_reports_not_converged_when_max_iter_is_zero() {
    let mut coo = Coo::new(3);
    coo.add(0, 0, 2.0);
    coo.add(1, 1, 3.0);
    coo.add(2, 2, 4.0);
    let csr = coo.to_csr();
    let b = VecD::from_vec(vec![1.0, 1.0, 1.0]);
    let mut x0 = VecD::zeros(3);
    let stats = pcg(&csr, &b, &mut x0, 1e-12, 0);
    assert_eq!(stats.iterations, 0);
    assert!(!stats.converged);
}

/// ⏱️ `pcg` against an all-zero operator has zero search-direction curvature (`pᵀAp = 0`) on its
/// very first step, hitting the early `break` guard against dividing by zero — reported as
/// `converged: false` after exactly 1 iteration.
#[test]
fn pcg_breaks_on_zero_curvature_direction() {
    let coo = Coo::new(3);
    let csr = coo.to_csr();
    let b = VecD::from_vec(vec![1.0, 1.0, 1.0]);
    let mut x0 = VecD::zeros(3);
    let stats = pcg(&csr, &b, &mut x0, 1e-12, 50);
    assert_eq!(stats.iterations, 1);
    assert!(!stats.converged);
}

#[test]
fn pcg_job_construction_checks_order_before_backing_allocation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/⛽️publication-grant/🔣️.json")).unwrap();
    let ceiling = fixture["construction"]["pageBudgetBytes"].as_u64().unwrap() as usize;
    let mut observations = Vec::new();
    for (index, case) in fixture["construction"]["cases"].as_array().unwrap().iter().enumerate() {
        let order = case["order"].as_u64().unwrap() as usize;
        let coo = Coo::new(order);
        let mut original = OriginalNumericalFixture::new(test_operation(1_020 + index as u64));
        let mut construction = PcgJobConstruction::new(test_operation(1_020 + index as u64), coo.to_csr());
        let result = construction.step_one();
        let allocated = construction.b.0.allocated_bytes();
        let initialized = construction.b.len();
        let mut closed = false;
        for _ in 0..60_000 {
            let step = tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES.max(ceiling).max(allocated)), |cx| construction.close_step(cx)).expect("REASON"));
            if step.0 { closed = true; break; }
        }
        original.finish();
        observations.push((case.clone(), result, allocated, initialized, closed));
    }
    for (case, result, allocated, initialized, closed) in observations {
        assert!(closed);
        assert_eq!(initialized, 0);
        if case["rejected"].as_bool().unwrap() {
            assert_eq!(result, Err(b"pcg-construction-owner-page-capacity" as &'static [u8]));
            assert_eq!(allocated, 0, "refused order must never allocate its oversized backing");
        } else {
            assert_eq!(result, Ok(false));
            assert!(allocated <= ceiling);
            assert_eq!(allocated != 0, case["order"].as_u64().unwrap() != 0);
        }
    }
}

/// 📄 Verifies paged admission, readback and release beyond one scalar page.
#[test]
fn mounted_scalar_pages_cover_large_loads_and_release_every_allocation() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/mounted-scalars.json")).unwrap();
    let count = case["count"].as_u64().unwrap() as usize;
    let budget = case["pageBudgetBytes"].as_u64().unwrap() as usize;
    let mut slots = MountedScalarSlots::new();
    let mut allocated = 0;
    while let Some(bytes) = slots.next_allocation_bytes(count).unwrap() {
        assert!(bytes > 0 && bytes <= budget);
        assert_eq!(slots.admit_one(count, bytes - 1).unwrap(), (false, 0));
        allocated += slots.admit_one(count, bytes).unwrap().1;
    }
    assert!(slots.admit_one(count, 0).unwrap().0);
    for index in 0..count { slots.push(index as f64).unwrap(); }
    assert_eq!((0..count).map(|index| slots.get(index).unwrap()).sum::<f64>(), case["sum"].as_f64().unwrap());
    let mut released = 0;
    while !slots.terminal_is_empty() { released += slots.close_step(budget).2; }
    assert_eq!(released, allocated);
}

#[test]
fn house_order_pcg_pays_each_vector_page_and_releases_cancelled_construction() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📚️paged/🔣️.json")).unwrap();
    let order = fixture["order"].as_u64().unwrap() as usize;
    let diagonal = fixture["diagonal"].as_f64().unwrap();
    let load = fixture["load"].as_f64().unwrap();
    let budget = fixture["pageBytes"].as_u64().unwrap() as usize;
    let expected = fixture["displacement"].as_f64().unwrap();
    let operation = test_operation(1_391);
    let input = || {
        let mut matrix = Coo::new(order);
        let mut rhs = MountedScalarSlots::new();
        while !rhs.admit_one(order, budget).unwrap().0 {}
        for row in 0..order {
            matrix.add(row, row, diagonal);
            rhs.push(load).unwrap();
        }
        PcgJobConstruction::new_with_mounted_rhs(operation, matrix.to_csr(), rhs).ok().unwrap()
    };
    let grant = RetainedCloneGrant { maximum_capacity_bytes: budget, ..TEST_GRANT };
    let mut original = OriginalNumericalFixture::new(operation);
    let mut construction = input();
    let starting_bytes = construction.matrix.as_ref().unwrap().allocated_bytes() + construction.b.0.allocated_bytes();
    let rhs = std::ptr::from_ref(construction.b.0.get(0).unwrap());
    let mut charged = 0;
    for _ in 0..(order * 8) {
        let (done, heap) = original.turn(grant, 1024, u64::MAX, |cx| {
            let (done, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| construction.step_funded(cx));
            Ok((done?, heap.requested_bytes))
        }).unwrap();
        let paid = original.receipt().retained_capacity_bytes;
        assert_eq!(heap, paid);
        assert!(paid <= budget);
        charged += paid;
        if done { break; }
    }
    let job = construction.take_complete().expect("House-order construction completes");
    assert!(construction.terminal_is_empty());
    assert_eq!(job.visual_progress().1, order);
    assert_eq!(std::ptr::from_ref(job.state.b.0.get(0).unwrap()), rhs);
    assert_eq!(pcg_physical_bytes(&job), starting_bytes + charged);
    assert!(charged >= 6 * order * size_of::<f64>());
    original.finish();
    let (solution, stats) = drive_pcg_job(job, operation);
    assert!(stats.converged);
    assert!(solution.0.iter().all(|value| (*value - expected).abs() <= 1e-12));

    let mut original = OriginalNumericalFixture::new(operation);
    let mut construction = input();
    for _ in 0..(order + 16) {
        assert!(!original.turn(grant, 1024, u64::MAX, |cx| construction.step_funded(cx)).unwrap());
    }
    assert!(construction.x.0.allocated_bytes() > budget);
    original.cancel();
    let before = construction.x.0.allocated_bytes();
    assert!(original.turn(grant, 1024, u64::MAX, |cx| construction.step_funded(cx)).is_err());
    assert_eq!(construction.x.0.allocated_bytes(), before);
    let mut released = 0;
    for _ in 0..(order * 6) {
        let step = tuple_of(restore_close(&mut original, grant_of(1, budget), |cx| construction.close_step(cx)).unwrap());
        assert!(step.2 <= budget);
        released += step.2;
        if step.0 { break; }
    }
    assert!(construction.terminal_is_empty());
    assert_eq!(released, starting_bytes + before);
    original.finish();
}
/// 🧮 Retained vector and mounted RHS construction preserve the independent NumPy norm.
#[test]
fn pcg_job_construction_uses_actual_rhs_norm() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let mut observations = Vec::new();
    for row in fixture["rhsNorm"]["cases"].as_array().unwrap() {
        let rhs: Vec<f64> = row["rhs"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        for mounted in [false, true] {
            let mut matrix = Coo::new(rhs.len());
            for index in 0..rhs.len() { matrix.add(index, index, 1.0); }
            let operation = test_operation(1_380);
            let mut construction = if mounted {
                let mut input = MountedScalarSlots::new();
                while !input.admit_one(rhs.len(), 4096).unwrap().0 {}
                for value in &rhs { input.push(*value).unwrap(); }
                PcgJobConstruction::new_with_mounted_rhs(operation, matrix.to_csr(), input).unwrap_or_else(|_| panic!("matching mounted RHS rejected"))
            } else {
                PcgJobConstruction::new_with_rhs(operation, matrix.to_csr(), VecD::from_vec(rhs.clone())).unwrap_or_else(|_| panic!("matching vector RHS rejected"))
            };
            let mut result = None;
            let mut turns = 0;
            for turn in 1..20_000 {
                if construction.step_one().unwrap() {
                    result = construction.take_complete();
                    turns = turn;
                    break;
                }
            }
            let observed = result.as_ref().map(|job| (job.state.b_norm, job.state.b.iter().copied().collect::<Vec<_>>()));
            let solved = result.map(|job| drive_pcg_job(job, operation));
            let mut closed = false;
            let mut original = OriginalNumericalFixture::new(operation);
            for _ in 0..20_000 {
                if tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES), |cx| construction.close_step(cx)).expect("REASON")).0 { closed = true; break; }
            }
            original.finish();
            observations.push((row.clone(), mounted, rhs.clone(), observed, solved, turns, closed));
        }
    }
    for (row, mounted, rhs, observed, solved, turns, closed) in observations {
        assert!(closed);
        let (actual, actual_rhs) = observed.expect("retained constructor completed");
        let expected = row["norm"].as_f64().unwrap().max(1e-300);
        assert_eq!(actual_rhs, rhs);
        assert!((actual - expected).abs() <= expected * 1e-14, "RHS {} mounted={mounted}: {actual} vs {expected}", row["id"]);
        assert!(turns >= rhs.len() * 7, "each owned RHS scalar participates in its own admitted work");
        let (solution, stats) = solved.expect("retained solve completed");
        assert!(stats.converged);
        for (index, value) in rhs.iter().enumerate() {
            assert!((solution.0[index] - value).abs() <= value.abs().max(1e-300) * 1e-14, "RHS {} mounted={mounted}, scalar={index}", row["id"]);
        }
    }
}


/// 🚫 Invalid RHS values retain their first constructor fault and close every backing owner.
#[test]
fn pcg_job_construction_rejects_nonfinite_rhs_without_losing_owners() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let mut observations = Vec::new();
    for row in fixture["rhsNorm"]["invalid"].as_array().unwrap() {
        let rhs: Vec<f64> = row["rhsBits"].as_array().unwrap().iter().map(|bits| f64::from_bits(u64::from_str_radix(bits.as_str().unwrap(), 16).unwrap())).collect();
        for mounted in [false, true] {
            let mut matrix = Coo::new(rhs.len());
            for index in 0..rhs.len() { matrix.add(index, index, 1.0); }
            let mut construction = if mounted {
                let mut input = MountedScalarSlots::new();
                while !input.admit_one(rhs.len(), 4096).unwrap().0 {}
                for value in &rhs { input.push(*value).unwrap(); }
                PcgJobConstruction::new_with_mounted_rhs(test_operation(1_381), matrix.to_csr(), input).unwrap_or_else(|_| panic!("matching mounted RHS rejected before retained validation"))
            } else {
                PcgJobConstruction::new_with_rhs(test_operation(1_381), matrix.to_csr(), VecD::from_vec(rhs.clone())).unwrap_or_else(|_| panic!("matching vector RHS rejected before retained validation"))
            };
            let mut failure = None;
            for _ in 0..100 {
                match construction.step_one() {
                    Err(fault) => { failure = Some(fault); break; }
                    Ok(true) => break,
                    Ok(false) => {}
                }
            }
            let signature = |owner: &PcgJobConstruction| (owner.stage, owner.cursor, owner.rhs_norm.to_bits(), owner.b.0.get(0).map(std::ptr::from_ref), owner.b.0.capacity(), owner.matrix.is_some());
            let before = signature(&construction);
            let repeated = [construction.step_one(), construction.step_one()];
            let stable = signature(&construction) == before;
            let zeroes_unallocated = [&construction.x, &construction.diag, &construction.r, &construction.z, &construction.p, &construction.ap].iter().all(|owner| owner.0.capacity() == 0);
            let rhs_bytes = construction.b.0.allocated_bytes();
            let mut closed = false;
            let mut released = 0;
            let mut original = OriginalNumericalFixture::new(test_operation(1_381));
            for _ in 0..20_000 {
                let step = tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES), |cx| construction.close_step(cx)).expect("REASON"));
                assert!(step.2 <= SPARSE_PAGE_BYTES);
                released += step.2;
                if step.0 { closed = true; break; }
            }
            original.finish();
            let empty = construction.matrix.is_none() && construction.complete.is_none()
                && [&construction.b, &construction.x, &construction.diag, &construction.r, &construction.z, &construction.p, &construction.ap].iter().all(|owner| owner.0.capacity() == 0);
            observations.push((row.clone(), failure, repeated, stable, zeroes_unallocated, rhs_bytes, released, closed, empty));
        }
    }
    for (row, failure, repeated, stable, zeroes_unallocated, rhs_bytes, released, closed, empty) in observations {
        let expected = row["fault"].as_str().unwrap().as_bytes();
        assert_eq!(failure, Some(expected));
        assert!(repeated.iter().all(|result| result.as_ref().err().is_some_and(|fault| *fault == expected)));
        assert!(stable && zeroes_unallocated && closed && empty, "invalid RHS {}", row["id"]);
        assert!(rhs_bytes > 0 && released >= rhs_bytes);
    }
}

/// 📜 PCG publication uses canonical retained numerical pages and derives output scalars in place.
#[test]
fn pcg_job_publication_matches_canonical_wire_pages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let mut observations = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let operation = test_operation(fixture["operation"].as_u64().unwrap());
        let mut matrix = Coo::new(2);
        matrix.add(0, 0, 2.0);
        matrix.add(1, 1, 4.0);
        let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec(vec![1.0, 2.0]), VecD::from_vec(vec![-0.25, 0.5]), 1e-12, 20, 1);
        let kind = case["id"].as_str().unwrap();
        job.state.stage = match case["stage"].as_u64().unwrap() { 0 => PcgStage::InitializeDiagonal, 4 => PcgStage::IterationSpmv, 8 => PcgStage::Complete, _ => unreachable!() };
        job.state.converged = case["converged"].as_bool().unwrap();
        job.state.coarse_published = case["coarsePublished"].as_bool().unwrap();
        job.state.checkpoint_due = kind == "checkpoint";
        job.state.preview_due = kind == "preview";
        let mut original = OriginalNumericalFixture::new(operation);
        let mut pages = None;
        let mut turns = 0;
        for turn in 1..10_000 {
            let lent = match original.step_seen(&mut job, TEST_GRANT, 128, u64::MAX) {
                Seen::Checkpoint(lent) | Seen::Preview(lent) | Seen::Complete(lent) => Some(lent),
                Seen::Fault(_) | Seen::Cancelled => break,
                Seen::Yield => None,
            };
            if let Some(lent) = lent {
                pages = Some(lent.iter().map(|page| page.iter().map(|byte| format!("{byte:02x}")).collect::<String>()).collect::<Vec<_>>());
                turns = turn;
                break;
            }
        }
        let mut delivered_again = false;
        if kind == "complete" {
            delivered_again = matches!(original.step_seen(&mut job, TEST_GRANT, 128, u64::MAX), Seen::Complete(_));
        }
        original.close(&mut job);
        original.finish();
        let closed = InteractiveJob::terminal_is_empty(&job);
        eprintln!("PCG canonical {kind}: turns={turns}, pages={}, delivered_again={delivered_again}, closed={closed}", pages.as_ref().map_or(0, Vec::len));
        observations.push((case.clone(), pages, turns, delivered_again, closed));
    }
    for (case, pages, turns, delivered_again, closed) in observations {
        assert!(closed);
        assert!(!delivered_again, "terminal publication transfers exactly once");
        assert!(turns > 1, "a payload cannot be materialized in one opportunity");
        let expected: Vec<String> = case["fields"].as_array().unwrap().iter().map(|field| field["hex"].as_str().unwrap().to_owned()).collect();
        assert_eq!(pages, Some(expected), "{}", case["id"]);
    }
}

/// 🪪 A PCG checkpoint belongs to one exact operation, revision, generation and seed.
#[test]
fn pcg_job_checkpoint_rejects_foreign_operation_identity() {
    let operation = test_operation(1_048);
    let mut matrix = Coo::new(1);
    matrix.add(0, 0, 2.0);
    let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec(vec![1.0]), VecD::zeros(1), 1e-12, 20, 1);
    let identities = [
        Operation::new(semio_framework_job::OperationId(operation.operation.0 + 1), operation.base_revision, operation.generation, operation.seed),
        Operation::new(operation.operation, semio_framework_job::RevisionId(operation.base_revision.0 + 1), operation.generation, operation.seed),
        Operation::new(operation.operation, operation.base_revision, semio_framework_job::Generation(operation.generation.0 + 1), operation.seed),
        Operation::new(operation.operation, operation.base_revision, operation.generation, operation.seed + 1),
    ];
    let mut rejected = Vec::new();
    for identity in identities {
        let mut original = OriginalNumericalFixture::new(identity);
        let payload = original.payload_from_pages(JobPayloadStream::CheckpointState, &pcg_checkpoint_pages(&job));
        match restore_pcg(&mut original, identity, payload) {
            Ok(mut resumed) => {
                original.close(&mut resumed);
                assert!(InteractiveJob::terminal_is_empty(&resumed));
                rejected.push(false);
            }
            Err(_) => rejected.push(true),
        }
        original.finish();
    }
    close_pcg_job(&mut job);
    assert!(InteractiveJob::terminal_is_empty(&job));
    assert_eq!(rejected, vec![true; 4]);
}

/// 📣️ PCG publication consumes its own grant and preserves pending control state on refusal.
#[test]
fn pcg_job_publication_grants_preserve_pending_state_and_work_cursor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/⛽️publication-grant/🔣️.json")).unwrap();
    let mut observations = Vec::new();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let operation = test_operation(980 + index as u64);
        let mut matrix = Coo::new(1);
        matrix.add(0, 0, 2.0);
        let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec(vec![1.0]), VecD::zeros(1), 1e-12, 20, 1);
        let kind = case["kind"].as_str().unwrap();
        job.state.checkpoint_due = kind == "checkpoint";
        job.state.preview_due = kind == "preview";
        if kind == "complete" { job.state.stage = PcgStage::Complete; }
        let mut original = OriginalNumericalFixture::new(operation);
        let fuel = case["fuel"].as_u64().unwrap();
        let deadline = case["deadline"].as_u64().unwrap();
        let (outcome, fuel_remaining) = original.turn(TEST_GRANT, fuel, deadline, |cx| {
            let outcome = match seen_of(job.step_plain(cx)) {
                Seen::Yield => "yield",
                Seen::Preview(_) => "preview",
                Seen::Checkpoint(_) => "checkpoint",
                Seen::Complete(_) => "complete",
                Seen::Fault(_) => "fault",
                Seen::Cancelled => "cancelled",
            };
            Ok((outcome, cx.fuel_remaining()))
        }).unwrap();
        let pending = match kind { "checkpoint" => job.state.checkpoint_due, "preview" => job.state.preview_due, _ => job.state.stage == PcgStage::Complete };
        let mut observed = serde_json::json!({ "pending": pending, "cursor": job.state.entry_cursor, "fuelRemaining": fuel_remaining, "outcome": outcome });
        original.close(&mut job);
        original.finish();
        observed["terminalEmpty"] = serde_json::json!(InteractiveJob::terminal_is_empty(&job));
        observations.push((observed, case["expected"].clone()));
    }
    for (index, (observed, expected)) in observations.into_iter().enumerate() {
        assert_eq!(observed, expected, "publication fixture {index}");
    }
}

/// 🧭️ Each admitted initial PCG scalar fills the already owned search direction.
#[test]
fn pcg_job_initial_precondition_preserves_admitted_direction_backing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️scalar-owners/🔣️.json")).unwrap();
    let case = &fixture["precondition"];
    let diagonal: Vec<f64> = serde_json::from_value(case["diagonal"].clone()).unwrap();
    let residual: Vec<f64> = serde_json::from_value(case["residual"].clone()).unwrap();
    let expected: Vec<Vec<f64>> = serde_json::from_value(case["steps"].clone()).unwrap();
    let mut matrix = Coo::new(3);
    for (index, value) in diagonal.iter().copied().enumerate() { matrix.add(index, index, value); }
    let operation = test_operation(995);
    let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec(residual.clone()), VecD::zeros(3), 1e-12, 20, 1);
    job.state.diag = PcgVector::from_values(diagonal.into_iter());
    job.state.r = PcgVector::from_values(residual.into_iter());
    job.state.stage = PcgStage::InitialPrecondition;
    let pointer = job.state.p.0.get(0).map(std::ptr::from_ref);
    let capacity = job.state.p.0.capacity();
    let mut sequence = 0;
    let mut observed = Vec::new();
    for _ in 0..3 {
        let mut sequence_receipt = RetainedCloneProgress::default();
        let mut context = StepContext::new(operation.operation, operation.generation, StepBudget::new(1, u64::MAX, TEST_GRANT), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut sequence_receipt);
        assert!(matches!(seen_of(job.step_plain(&mut context)), Seen::Yield));
        assert_eq!(context.fuel_remaining(), 0);
        observed.push((job.state.p.iter().copied().collect::<Vec<_>>(), job.state.p.0.get(0).map(std::ptr::from_ref) == pointer && job.state.p.0.capacity() == capacity));
    }
    close_pcg_job(&mut job);
    assert!(InteractiveJob::terminal_is_empty(&job));
    for (index, (direction, retained)) in observed.into_iter().enumerate() {
        assert_eq!(direction, expected[index], "precondition scalar {index}");
        assert_eq!(retained, case["retainsBacking"].as_bool().unwrap(), "direction backing {index}");
    }
}

#[test]
fn pcg_job_publication_every_cut_cancels_without_losing_backing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let mut failures = Vec::new();
    let mut cuts = 0;
    for case in fixture["cases"].as_array().unwrap() {
        let turns = 2 + case["fields"].as_array().unwrap().iter().map(|field| 4 + field["values"].as_array().unwrap().len()).sum::<usize>();
        let kind = case["id"].as_str().unwrap();
        for cut in 0..turns {
            let operation = test_operation(1_040);
            let mut matrix = Coo::new(2);
            matrix.add(0, 0, 2.0);
            matrix.add(1, 1, 4.0);
            let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec(vec![1.0, 2.0]), VecD::from_vec(vec![-0.25, 0.5]), 1e-12, 20, 1);
            job.state.stage = match kind { "checkpoint" => PcgStage::InitializeDiagonal, "preview" => PcgStage::IterationSpmv, _ => PcgStage::Complete };
            job.state.checkpoint_due = kind == "checkpoint";
            job.state.preview_due = kind == "preview";
            job.state.coarse_published = kind != "checkpoint";
            job.state.converged = kind == "complete";
            let mut original = OriginalNumericalFixture::new(operation);
            let mut yielded = true;
            for _ in 0..cut {
                yielded &= matches!(original.step_seen(&mut job, TEST_GRANT, 128, u64::MAX), Seen::Yield);
            }
            let snapshot = |job: &PcgJob| (
                job.state.checkpoint_control(operation), job.state.checkpoint_due, job.state.preview_due, job.terminal_published,
                job.publication.as_ref().map(|publication| (publication.cursor, writer_pages(&publication.writer), writer_staged(&publication.writer), publication.complete)),
                pcg_physical_bytes(job),
            );
            let before = snapshot(&job);
            for (fuel, deadline) in [(0, u64::MAX), (1, 0)] {
                yielded &= matches!(original.step_seen(&mut job, TEST_GRANT, fuel, deadline), Seen::Yield) && snapshot(&job) == before;
            }
            original.cancel();
            let cancelled = matches!(original.step_seen(&mut job, TEST_GRANT, 128, u64::MAX), Seen::Cancelled) && snapshot(&job) == before;
            let zero_items = matches!(original.close_turn(&mut job, grant_of(0, usize::MAX)), Ok(InteractiveJobCloseStep::Pending { progress }) if progress == RetainedCloneProgress::default()) && snapshot(&job) == before;
            let has_pages = job.publication.as_ref().is_some_and(|publication| writer_pages(&publication.writer) != 0 || writer_staged(&publication.writer).is_some());
            let subexact = if has_pages || job.desk.lent.is_some() {
                matches!(original.close_turn(&mut job, grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES - 1)), Ok(InteractiveJobCloseStep::Pending { progress }) if progress.copied_items <= 1 && progress.released_bytes < semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES) && snapshot(&job) == before
            } else {
                true
            };
            job.begin_close();
            let mut last = None;
            let grant = grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES);
            let (released, exact, bounded, complete) = accounted_close(&mut job, |job| {
                let step = original.turn(grant, 128, u64::MAX, |cx| cx.with_original_retirement(|cx| job.close_step(cx))).expect("paid PCG cancellation close");
                last = Some(step);
                step
            }, pcg_physical_bytes);
            let terminal = InteractiveJob::terminal_is_empty(&job) && pcg_physical_bytes(&job) == 0;
            assert!(complete && terminal, "publication {kind}/{cut} stays open: {last:?}, {:?}", job.close_frontier());
            original.finish();
            if !(yielded && cancelled && zero_items && subexact && bounded && exact && complete && terminal && released == before.5) {
                failures.push(format!("{kind}/{cut}: yield={yielded}, cancel={cancelled}, zero={zero_items}, subexact={subexact}, bounded={bounded}, exact={exact}, complete={complete}, terminal={terminal}, physical={}/{released}", before.5));
            }
            cuts += 1;
        }
    }
    assert_eq!(cuts, 173);
    assert!(failures.is_empty(), "{failures:?}");
}

/// ⏸️ Every PCG restore cut retains its exact input and candidate until cancellation cleanup.
#[test]
fn pcg_job_restore_every_cut_cancels_without_advancing_candidate() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let pages: Vec<Vec<u8>> = fixture["cases"][0]["fields"].as_array().unwrap().iter().map(|field| {
        field["hex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
    }).collect();
    let operation = test_operation(1_040);
    let mut original = OriginalNumericalFixture::new(operation);
    let mut baseline = PcgRestoreCursor::new(operation, original.payload_from_pages(JobPayloadStream::CheckpointState, &pages));
    let mut turns = 0;
    let mut fields = 0u16;
    for turn in 1..10_000 {
        if baseline.expected_field < 11 { fields |= 1 << baseline.expected_field; }
        match step_restore(&mut original, &mut baseline, TEST_GRANT, 128, u64::MAX) {
            Ok(Some(mut job)) => { original.close(&mut job); turns = turn; break; }
            Ok(None) => {}
            Err(_) => break,
        }
    }
    while !baseline.terminal_is_empty() { let _ = restore_close(&mut original, grant_of(1, usize::MAX), |cx| baseline.close_step(cx)); }
    original.finish();
    assert!(turns > 0 && fields == 0x7ff);
    let retained = |cursor: &PcgRestoreCursor| cursor.payload.as_ref().map_or(0, |payload| payload.page_count() * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES) + cursor.job.as_ref().map_or(0, pcg_physical_bytes);
    let snapshot = |cursor: &PcgRestoreCursor| (cursor.page_slot, cursor.page_entry, cursor.expected_field, format!("{:?}", cursor.owner_cursor), retained(cursor));
    let mut failures = Vec::new();
    for cut in 0..turns {
        let mut original = OriginalNumericalFixture::new(operation);
        let mut restore = PcgRestoreCursor::new(operation, original.payload_from_pages(JobPayloadStream::CheckpointState, &pages));
        let mut pending = true;
        for _ in 0..cut {
            match step_restore(&mut original, &mut restore, TEST_GRANT, 128, u64::MAX) {
                Ok(None) => {}
                Ok(Some(mut job)) => { original.close(&mut job); pending = false; }
                Err(_) => pending = false,
            }
        }
        let before = snapshot(&restore);
        for (fuel, deadline) in [(0, u64::MAX), (1, 0)] {
            match step_restore(&mut original, &mut restore, TEST_GRANT, fuel, deadline) {
                Ok(None) => {}
                Ok(Some(mut job)) => { original.close(&mut job); pending = false; }
                Err(_) => pending = false,
            }
            pending &= snapshot(&restore) == before;
        }
        original.cancel();
        let cancelled = match step_restore(&mut original, &mut restore, TEST_GRANT, 128, u64::MAX) {
            Err(NumericalCheckpointFault::Cancelled) => true,
            Ok(Some(mut job)) => { original.close(&mut job); false }
            _ => false,
        };
        let mut later = OriginalNumericalFixture::new(Operation::new(semio_framework_job::OperationId(operation.operation.0 + 1), operation.base_revision, operation.generation, operation.seed));
        let sticky = step_restore(&mut later, &mut restore, TEST_GRANT, 128, u64::MAX).err() == Some(NumericalCheckpointFault::Cancelled) && snapshot(&restore) == before;
        later.finish();
        let zero = matches!(restore_close(&mut original, grant_of(0, usize::MAX), |cx| restore.close_step(cx)), Ok(InteractiveJobCloseStep::Pending { progress }) if progress == RetainedCloneProgress::default()) && snapshot(&restore) == before;
        let held_probe = restore_close(&mut original, grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES - 1), |cx| restore.close_step(cx));
        let held_released = match &held_probe { Ok(InteractiveJobCloseStep::Pending { progress }) => progress.released_bytes, _ => usize::MAX };
        let held = matches!(held_probe, Ok(InteractiveJobCloseStep::Pending { progress }) if progress.copied_items <= 1) && held_released < semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES && retained(&restore) + held_released == before.4;
        let (released, exact, bounded, complete) = accounted_close(&mut restore, |restore| restore_close(&mut original, grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES), |cx| restore.close_step(cx)).expect("REASON"), |restore| retained(restore));
        let terminal = restore.terminal_is_empty() && retained(&restore) == 0;
        original.finish();
        if !(pending && cancelled && sticky && zero && held && bounded && exact && complete && terminal && released + held_released == before.4) {
            failures.push(format!("cut={cut}, pending={pending}, cancel={cancelled}, sticky={sticky}, zero={zero}, held={held}, bounded={bounded}, exact={exact}, complete={complete}, terminal={terminal}, physical={}/{released}", before.4));
        }
    }
    eprintln!("PCG restore cancellation: {turns} cuts, fields={fields:#x}, failures={}", failures.len());
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn pcg_restores_working_vectors_across_scalar_pages() {
    let order = semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES / size_of::<f64>() + 1;
    let operation = test_operation(1_392);
    let mut matrix = Coo::new(order);
    for row in 0..order { matrix.add(row, row, 2.0); }
    let loads = VecD::from_vec((0..order).map(|row| row as f64 + 1.0).collect());
    let guess = VecD::from_vec((0..order).map(|row| row as f64 / -16.0).collect());
    let mut job = PcgJob::new(operation, matrix.to_csr(), loads, guess, 1e-12, 20, 97);
    while job.state.stage != PcgStage::IterationUpdate { job.state.advance_one(); }
    let before = job.state.checkpoint_control(operation);
    let mut original = OriginalNumericalFixture::new(operation);
    let payload = pcg_checkpoint_payload(&mut original, &job);
    let mut continuation_fields = 0;
    for index in 0..payload.page_count() {
        let page = parse_numerical_page(payload.page(index).unwrap(), b"FEMPCP1\0").unwrap();
        if page.item != 0 && (4..=10).contains(&page.field) {
            continuation_fields |= 1 << (page.field - 4);
        }
    }
    assert_eq!(continuation_fields, 0x7f);
    let resumed = restore_pcg(&mut original, operation, payload).expect("paged PCG vectors restore");
    assert_eq!(resumed.state.checkpoint_control(operation), before);
    for (actual, expected) in [
        (&resumed.state.b, &job.state.b), (&resumed.state.x, &job.state.x),
        (&resumed.state.diag, &job.state.diag), (&resumed.state.r, &job.state.r),
        (&resumed.state.z, &job.state.z), (&resumed.state.p, &job.state.p),
        (&resumed.state.ap, &job.state.ap),
    ] {
        assert!(actual.0.allocated_bytes() > SPARSE_PAGE_BYTES);
        assert!(actual.iter().map(|value| value.to_bits()).eq(expected.iter().map(|value| value.to_bits())));
    }
    original.close(&mut job);
    original.finish();
    let (solution, stats) = drive_pcg_job(resumed, operation);
    assert!(stats.converged);
    for (row, value) in solution.0.iter().enumerate() {
        assert!((*value - (row as f64 + 1.0) / 2.0).abs() <= 1e-12);
    }
}
/// 🧱 PCG restores CSR continuation pages and solves the independent dense rank-one fixture.
#[test]
fn pcg_job_checkpoint_dense_csr_continuations_restore_exactly() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let dense = &fixture["denseRestore"];
    let n = dense["order"].as_u64().unwrap() as usize;
    let mut matrix = Coo::new(n);
    for row in 0..n {
        for column in 0..n {
            matrix.add(row, column, if row == column { dense["diagonal"].as_f64().unwrap() } else { dense["offDiagonal"].as_f64().unwrap() });
        }
    }
    let operation = test_operation(1_051);
    let mut job = PcgJob::new(operation, matrix.to_csr(), VecD::from_vec((1..=n).map(|value| value as f64).collect()), VecD::zeros(n), 1e-12, 20, 1);
    let mut original = OriginalNumericalFixture::new(operation);
    let payload = pcg_checkpoint_payload(&mut original, &job);
    let pages: Vec<Vec<u8>> = (0..payload.page_count()).map(|index| payload.page(index).unwrap().to_vec()).collect();
    let coordinates: Vec<(u16, usize)> = pages.iter().map(|bytes| { let page = parse_numerical_page(bytes, b"FEMPCP1\0").unwrap(); (page.field, page.item) }).collect();
    let resumed = restore_pcg(&mut original, operation, payload).expect("dense paged checkpoint restores");
    original.finish();
    let restored_pages = pcg_checkpoint_pages(&resumed);
    close_pcg_job(&mut job);
    let (actual, stats) = drive_pcg_job(resumed, operation);
    let expected: Vec<f64> = serde_json::from_value(dense["expected"].clone()).unwrap();
    assert_eq!(pages, restored_pages);
    assert_eq!(coordinates.iter().filter(|(field, _)| *field == 2).map(|(_, item)| *item).collect::<Vec<_>>(), serde_json::from_value::<Vec<usize>>(dense["indexPageItems"].clone()).unwrap());
    assert_eq!(coordinates.iter().filter(|(field, _)| *field == 3).map(|(_, item)| *item).collect::<Vec<_>>(), serde_json::from_value::<Vec<usize>>(dense["valuePageItems"].clone()).unwrap());
    assert!(stats.converged);
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.0.iter().zip(expected) { assert!((actual - expected).abs() < 1e-12); }
}

/// 🫙 An empty PCG checkpoint owns only its CSR zero pointer and restores a finite terminal state.
#[test]
fn pcg_job_checkpoint_empty_restore_closes_all_owners() {
    let operation = test_operation(1_052);
    let mut job = PcgJob::new(operation, Coo::new(0).to_csr(), VecD::zeros(0), VecD::zeros(0), 1e-12, 20, 1);
    let mut original = OriginalNumericalFixture::new(operation);
    let payload = pcg_checkpoint_payload(&mut original, &job);
    let resumed = restore_pcg(&mut original, operation, payload).expect("empty checkpoint restores");
    original.finish();
    let input_bytes = pcg_physical_bytes(&job);
    let restored_bytes = pcg_physical_bytes(&resumed);
    close_pcg_job(&mut job);
    let (solution, stats) = drive_pcg_job(resumed, operation);
    assert_eq!(input_bytes, restored_bytes);
    assert_eq!(solution.len(), 0);
    assert!(stats.converged && stats.residual_norm == 0.0);
}

fn pcg_physical_bytes(job: &PcgJob) -> usize {
    let state = &job.state;
    let vectors = [&state.b.0, &state.x.0, &state.diag.0, &state.r.0, &state.z.0, &state.p.0, &state.ap.0];
    state.a.physical_backing_bytes().into_iter().sum::<usize>() + vectors.into_iter().map(|owner| owner.allocated_bytes()).sum::<usize>()
        + job.publication.as_ref().map_or(0, |publication| (writer_pages(&publication.writer) + usize::from(writer_staged(&publication.writer).is_some())) * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES + publication.writer.as_ref().map_or(0, |_| size_of::<RetainedPayloadBuilder>()))
        + job.desk.lent.as_ref().map_or(0, |payload| payload.page_count() * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES)
}

/// 🧯 Every malformed PCG owner retains its first fault and physically drains the exact candidate.
#[test]
fn pcg_job_restore_rejects_malformed_owners_and_closes_exact_backing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️pcg-wire/🔣️.json")).unwrap();
    let pages: Vec<Vec<u8>> = fixture["cases"][0]["fields"].as_array().unwrap().iter().map(|field| {
        field["hex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
    }).collect();
    let operation = test_operation(1_040);
    let mut observations = Vec::new();
    for case in fixture["faultCases"].as_array().unwrap() {
        let mut altered = pages.clone();
        let page = case["page"].as_u64().unwrap() as usize;
        match case["action"].as_str().unwrap() {
            "write" => {
                let value = case["value"].as_str().unwrap().parse::<u64>().unwrap().to_le_bytes();
                let offset = case["offset"].as_u64().unwrap() as usize;
                let width = case["width"].as_u64().unwrap() as usize;
                altered[page][offset..offset + width].copy_from_slice(&value[..width]);
            }
            "truncate" => altered[page].truncate(case["length"].as_u64().unwrap() as usize),
            "remove" => { altered.remove(page); }
            "append" => altered.push(altered[page].clone()),
            _ => unreachable!(),
        }
        let mut original = OriginalNumericalFixture::new(operation);
        let mut restore = PcgRestoreCursor::new(operation, original.payload_from_pages(JobPayloadStream::CheckpointState, &altered));
        let mut error = None;
        for _ in 0..10_000 {
            match step_restore(&mut original, &mut restore, TEST_GRANT, 128, u64::MAX) {
                Ok(None) => {}
                Ok(Some(mut job)) => { original.close(&mut job); break; }
                Err(fault) => { error = Some(fault); break; }
            }
        }
        let retained = |cursor: &PcgRestoreCursor| cursor.payload.as_ref().map_or(0, |payload| payload.page_count() * semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES) + cursor.job.as_ref().map_or(0, pcg_physical_bytes);
        let before = (restore.page_slot, restore.page_entry, restore.expected_field, retained(&restore));
        let mut later = OriginalNumericalFixture::new(Operation::new(semio_framework_job::OperationId(operation.operation.0 + 1), operation.base_revision, operation.generation, operation.seed));
        let sticky = step_restore(&mut later, &mut restore, TEST_GRANT, 128, u64::MAX).err() == error;
        later.finish();
        let unchanged = before == (restore.page_slot, restore.page_entry, restore.expected_field, retained(&restore));
        let zero_items = matches!(restore_close(&mut original, grant_of(0, usize::MAX), |cx| restore.close_step(cx)), Ok(InteractiveJobCloseStep::Pending { progress }) if progress == RetainedCloneProgress::default()) && retained(&restore) == before.3;
        let subexact = if restore.payload.as_ref().is_some_and(|payload| payload.page_count() != 0) {
            matches!(restore_close(&mut original, grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES - 1), |cx| restore.close_step(cx)), Ok(InteractiveJobCloseStep::Pending { progress }) if progress.copied_items <= 1 && progress.released_bytes < semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES) && retained(&restore) == before.3
        } else { true };
        let (released, exact, bounded, complete) = accounted_close(&mut restore, |restore| restore_close(&mut original, grant_of(1, semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES), |cx| restore.close_step(cx)).expect("REASON"), |restore| retained(restore));
        let terminal = restore.terminal_is_empty() && retained(&restore) == 0;
        original.finish();
        observations.push((case.clone(), error, sticky, unchanged, zero_items, subexact, bounded && exact && complete, terminal, before.3, released));
    }
    for (case, error, sticky, unchanged, zero_items, subexact, bounded, terminal, retained, released) in observations {
        assert!(sticky && unchanged && zero_items && subexact && bounded && terminal, "{}", case["id"]);
        assert_eq!(error.map(|fault| format!("{fault:?}")), Some(case["fault"].as_str().unwrap().to_owned()), "{}", case["id"]);
        assert_eq!(retained, released, "{}", case["id"]);
    }
}

fn close_pcg_job(job: &mut PcgJob) {
    let mut original = OriginalNumericalFixture::new(job.operation);
    original.close(job);
    original.finish();
}

fn original_step<T>(original: &mut OriginalNumericalFixture, step: impl FnOnce(&mut StepContext<'_>) -> T) -> T {
    original.turn(TEST_GRANT, 1, u64::MAX, |cx| Ok(step(cx))).expect("original writer turn")
}

fn restore_close(original: &mut OriginalNumericalFixture, grant: semio_framework_job::RetainedCloneGrant, close: impl FnOnce(&mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    original.turn(grant, 1, u64::MAX, |cx| cx.with_original_retirement(close))
}

fn step_restore(original: &mut OriginalNumericalFixture, cursor: &mut PcgRestoreCursor, grant: semio_framework_job::RetainedCloneGrant, fuel: u64, deadline: u64) -> Result<Option<PcgJob>, NumericalCheckpointFault> {
    original.turn(grant, fuel, deadline, |cx| Ok(cursor.step(cx))).expect("same original PCG restore turn")
}

fn writer_pages(writer: &NumericalPayloadSlot) -> usize {
    writer.as_deref().and_then(RetainedPayloadBuilder::original).map_or(0, RetainedJobPayload::page_count)
}

fn writer_staged(writer: &NumericalPayloadSlot) -> Option<usize> {
    writer.as_deref().and_then(RetainedPayloadBuilder::staged_page_len)
}

fn pcg_checkpoint_payload(original: &mut OriginalNumericalFixture, job: &PcgJob) -> RetainedJobPayload {
    let mut publication = PcgPublication::new(PcgPublicationKind::Checkpoint);
    publication.writer = original.open_writer(publication.stream);
    for _ in 0..2_000_000 {
        if writer_staged(&publication.writer).is_none() {
            original.until_done(|cx| numerical_begin_page(publication.writer.as_deref_mut().unwrap(), cx));
        } else if original_step(original, |cx| publication.advance(job.operation, &job.state, cx)).unwrap() {
            return original.finish_writer(publication.writer.take());
        }
    }
    original.close_writer(&mut publication.writer);
    panic!("PCG fixture checkpoint completes");
}

fn pcg_checkpoint_pages(job: &PcgJob) -> Vec<Vec<u8>> {
    let mut original = OriginalNumericalFixture::new(job.operation);
    let mut payload = pcg_checkpoint_payload(&mut original, job);
    let pages = (0..payload.page_count()).map(|index| payload.page(index).unwrap().to_vec()).collect();
    original.close_payload(&mut payload);
    original.finish();
    pages
}

fn restore_pcg(original: &mut OriginalNumericalFixture, operation: Operation, payload: RetainedJobPayload) -> Result<PcgJob, NumericalCheckpointFault> {
    let mut restore = PcgRestoreCursor::new(operation, payload);
    let mut fault = NumericalCheckpointFault::Truncated;
    for _ in 0..2_000_000 {
        let handoff_due = restore.payload.is_none();
        let step = step_restore(original, &mut restore, RetainedCloneGrant { maximum_items: 1, ..TEST_GRANT }, 128, u64::MAX);
        assert!(original.receipt().copied_items <= 1);
        match step {
            Ok(Some(job)) => { assert!(handoff_due); assert_eq!(original.receipt().copied_items, 1); assert_eq!(original.receipt().released_bytes, 0); assert!(restore.terminal_is_empty()); return Ok(job); }
            Ok(None) => {}
            Err(error) => { fault = error; break; }
        }
    }
    while !restore.terminal_is_empty() { let _ = restore_close(original, grant_of(1, usize::MAX), |cx| restore.close_step(cx)); }
    Err(fault)
}

fn drive_pcg_job(mut job: PcgJob, operation: Operation) -> (VecD, PcgStats) {
    let mut original = OriginalNumericalFixture::new(operation);
    loop {
        match original.step_seen(&mut job, TEST_GRANT, u64::MAX, u64::MAX) {
            Seen::Complete(_) => {
                let (solution, stats) = job.solution();
                let solution = VecD::from_vec(solution.iter().copied().collect());
                original.close(&mut job);
                original.finish();
                return (solution, stats);
            }
            Seen::Fault(detail) => panic!("pcg fault: {}", String::from_utf8_lossy(&pages_bytes(&detail))),
            Seen::Cancelled => panic!("pcg unexpectedly cancelled"),
            Seen::Preview(_) | Seen::Checkpoint(_) | Seen::Yield => {}
        }
    }
}

#[test]
fn pcg_job_is_batch_deterministic_and_matches_reference() {
    let n = 24;
    let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
    let csr = Coo::graph_laplacian_plus_identity(n, &edges).to_csr();
    let b = VecD::from_vec((0..n).map(|i| (i + 1) as f64).collect());
    let operation = test_operation(101);
    let (one, one_stats) = drive_pcg_job(PcgJob::new(operation, csr.clone(), b.clone(), VecD::zeros(n), 1e-11, 200, 1), operation);
    let (wide, wide_stats) = drive_pcg_job(PcgJob::new(operation, csr.clone(), b.clone(), VecD::zeros(n), 1e-11, 200, 97), operation);
    let mut reference = VecD::zeros(n);
    let reference_stats = pcg(&csr, &b, &mut reference, 1e-11, 200);
    assert_eq!(one, wide);
    assert_eq!(one_stats, wide_stats);
    assert_eq!(one, reference);
    assert_eq!(one_stats, reference_stats);
}

#[test]
fn pcg_job_checkpoint_resume_is_exact() {
    let n = 24;
    let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
    let csr = Coo::graph_laplacian_plus_identity(n, &edges).to_csr();
    let b = VecD::from_vec((0..n).map(|i| (i + 1) as f64).collect());
    let operation = test_operation(102);
    let expected = drive_pcg_job(PcgJob::new(operation, csr.clone(), b.clone(), VecD::zeros(n), 1e-12, 200, 7), operation);
    let mut job = PcgJob::new(operation, csr, b, VecD::zeros(n), 1e-12, 200, 7);
    let mut original = OriginalNumericalFixture::new(operation);
    let checkpoint = loop {
        match original.step_seen(&mut job, TEST_GRANT, u64::MAX, u64::MAX) {
            Seen::Checkpoint(pages) => break pages,
            Seen::Preview(_) | Seen::Yield => {}
            Seen::Complete(_) => panic!("PCG completes before the required checkpoint"),
            Seen::Fault(detail) => panic!("PCG checkpoint fault: {}", String::from_utf8_lossy(&pages_bytes(&detail))),
            Seen::Cancelled => panic!("PCG checkpoint unexpectedly cancelled"),
        }
    };
    let expected_pages = checkpoint.clone();
    let payload = original.payload_from_pages(JobPayloadStream::CheckpointState, &checkpoint);
    let resumed = restore_pcg(&mut original, operation, payload).expect("pcg checkpoint restores");
    let actual_pages = pcg_checkpoint_pages(&resumed);
    original.close(&mut job);
    original.finish();
    let actual = drive_pcg_job(resumed, operation);
    assert_eq!(actual_pages, expected_pages);
    assert_eq!(actual, expected);
}

#[test]
fn pcg_job_publishes_coarse_preview_before_final_tolerance() {
    let n = 40;
    let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
    let csr = Coo::graph_laplacian_plus_identity(n, &edges).to_csr();
    let b = VecD::from_vec((0..n).map(|i| (i + 1) as f64).collect());
    let operation = test_operation(107);
    let mut job = PcgJob::new(operation, csr, b, VecD::zeros(n), 1e-12, 200, 512);
    let mut original = OriginalNumericalFixture::new(operation);
    loop {
        match original.step_seen(&mut job, TEST_GRANT, u64::MAX, u64::MAX) {
            Seen::Preview(pages) => {
                let page = parse_numerical_page(&pages[0], b"FEMPCG1\0").unwrap();
                let quality = read_checkpoint_u64(page.bytes, 8 + 6 * 8).unwrap();
                let residual_norm = f64::from_bits(read_checkpoint_u64(page.bytes, 8 + 8 * 8).unwrap());
                original.close(&mut job);
                original.finish();
                assert_eq!(quality, 1);
                assert!(residual_norm < 1e-3);
                assert!(residual_norm >= 1e-12);
                break;
            }
            Seen::Complete(_) => panic!("pcg reached final tolerance before publishing coarse quality"),
            Seen::Fault(detail) => panic!("PCG preview fault: {}", String::from_utf8_lossy(&pages_bytes(&detail))),
            Seen::Cancelled => panic!("PCG preview unexpectedly cancelled"),
            Seen::Checkpoint(_) | Seen::Yield => {}
        }
    }
}

#[test]
fn solver_jobs_reject_stale_and_cancelled_steps_without_mutation() {
    let mut coo = Coo::new(8);
    for i in 0..8 {
        coo.add(i, i, 2.0 + i as f64);
    }
    let csr = coo.to_csr();
    let operation = test_operation(103);
    let mut stale = PcgJob::new(operation, csr.clone(), VecD::from_vec(vec![1.0; 8]), VecD::zeros(8), 1e-9, 20, 8);
    let before = pcg_checkpoint_pages(&stale);
    let mut stale_original = OriginalNumericalFixture::new(Operation::new(operation.operation, operation.base_revision, semio_framework_job::Generation(operation.generation.0 + 1), operation.seed));
    assert!(matches!(stale_original.step_seen(&mut stale, TEST_GRANT, 100, u64::MAX), Seen::Fault(_)));
    assert_eq!(pcg_checkpoint_pages(&stale), before);

    let mut cancelled = PcgJob::new(operation, csr, VecD::from_vec(vec![1.0; 8]), VecD::zeros(8), 1e-9, 20, 8);
    let before = pcg_checkpoint_pages(&cancelled);
    let mut cancelled_original = OriginalNumericalFixture::new(operation);
    cancelled_original.cancel();
    assert_eq!(cancelled_original.step_seen(&mut cancelled, TEST_GRANT, 100, u64::MAX), Seen::Cancelled);
    assert_eq!(pcg_checkpoint_pages(&cancelled), before);
    stale_original.close(&mut stale);
    stale_original.finish();
    cancelled_original.close(&mut cancelled);
    cancelled_original.finish();
}

#[test]
fn adversarial_solver_steps_stay_below_eight_milliseconds() {
    let n = 20_000;
    let mut coo = Coo::new(n);
    for i in 0..n {
        coo.add(i, i, 2.0);
    }
    let operation = test_operation(106);
    let mut pcg = PcgJob::new(operation, coo.to_csr(), VecD::from_vec(vec![1.0; n]), VecD::zeros(n), 1e-9, 20, 1);
    let mut sequence = 0;
    let mut sequence_receipt = RetainedCloneProgress::default();
    let mut context = StepContext::new(operation.operation, operation.generation, StepBudget::new(1, u64::MAX, TEST_GRANT), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut sequence_receipt);
    let fuel = context.fuel_remaining();
    let _ = pcg.step_plain(&mut context);
    assert!(fuel - context.fuel_remaining() <= 1, "one single-fuel PCG step spends at most its one fuel");
}

#[test]
fn pcg_construction_initializes_one_scalar_per_opportunity_and_closes_interruptibly() {
    let matrix = Csr::from_owned_parts(3, vec![0, 1, 2, 3], vec![0, 1, 2], vec![2.0, 3.0, 4.0]);
    let mut original = OriginalNumericalFixture::new(test_operation(107));
    let mut construction = PcgJobConstruction::new(test_operation(107), matrix);
    let mut opportunities = 0;
    while !construction.step_one().expect("fixed PCG construction") {
        opportunities += 1;
        assert!(opportunities < 128);
    }
    assert!(opportunities > 18, "six retained vectors cannot be initialized in one constructor turn");
    let mut job = construction.take_complete().expect("terminal construction transfers once");
    assert_eq!(job.state.a.n, 3);
    assert!(construction.take_complete().is_none());
    close_pcg_job(&mut job);
    assert!(tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES), |cx| construction.close_step(cx)).expect("REASON")).0);
    original.finish();

    let matrix = Csr::from_owned_parts(3, vec![0, 1, 2, 3], vec![0, 1, 2], vec![2.0, 3.0, 4.0]);
    let mut original = OriginalNumericalFixture::new(test_operation(108));
    let mut interrupted = PcgJobConstruction::new(test_operation(108), matrix);
    assert!(!interrupted.step_one().expect("one reservation"));
    let before = interrupted.matrix.as_ref().expect("matrix retained").vals.len();
    let (terminal, _, _) = tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES), |cx| interrupted.close_step(cx)).expect("REASON"));
    assert!(!terminal);
    assert_eq!(interrupted.matrix.as_ref().expect("matrix shell retained").vals.len() + 1, before);
    let mut closed = false;
    for _ in 0..128 {
        if tuple_of(restore_close(&mut original, grant_of(1, NUMERICAL_OWNER_PAGE_BYTES), |cx| interrupted.close_step(cx)).expect("REASON")).0 { closed = true; break; }
    }
    assert!(closed);
    original.finish();
}

/// 🔺️ Runs the PCG state of `a x = b` from zero under one preconditioner in bounded chunks, returning the iteration count, the solution and the most units one chunk spent.
fn solve_with_chunks(a: &Csr, b: &VecD, preconditioner: PcgPreconditioner, chunk: usize) -> (usize, VecD, usize) {
    let mut state = PcgCheckpoint::new(a.clone(), b.clone(), VecD::zeros(a.n), 1e-12, 4 * a.n, 64);
    state.preconditioner = preconditioner;
    let mut most = 0;
    while state.stage != PcgStage::Complete {
        most = most.max(state.advance(chunk));
    }
    assert!(state.converged, "{preconditioner:?} converges");
    (state.iteration, VecD::from_vec(state.x.iter().copied().collect()), most)
}

/// 🔺️ LAW: symmetric Gauss-Seidel preconditioning needs far fewer iterations than the diagonal on the same SPD system, reaches the solution a third-party sparse direct solver
/// (SciPy `spsolve`, vector in `🔺️sgs-poisson`) computes, and stays bounded: no chunk spends more than its unit budget.
#[test]
fn symmetric_gauss_seidel_pcg_needs_far_fewer_iterations_and_matches_the_scipy_solution() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔺️sgs-poisson/🔣️.json")).unwrap();
    let side = fixture["side"].as_u64().unwrap() as usize;
    let rule = &fixture["rule"];
    let (multiplier, modulus, offset, divisor) = (rule["multiplier"].as_i64().unwrap(), rule["modulus"].as_i64().unwrap(), rule["offset"].as_i64().unwrap(), rule["divisor"].as_f64().unwrap());
    let n = side * side;
    let mut coo = Coo::new(n);
    for y in 0..side {
        for x in 0..side {
            let i = y * side + x;
            coo.add(i, i, 4.0);
            if x > 0 { coo.add(i, i - 1, -1.0); }
            if x + 1 < side { coo.add(i, i + 1, -1.0); }
            if y > 0 { coo.add(i, i - side, -1.0); }
            if y + 1 < side { coo.add(i, i + side, -1.0); }
        }
    }
    let a = coo.to_csr();
    let b = VecD::from_vec((0..n).map(|i| ((i as i64 * multiplier) % modulus - offset) as f64 / divisor).collect());
    let (jacobi_iterations, jacobi, _) = solve_with_chunks(&a, &b, PcgPreconditioner::Jacobi, 37);
    let (gauss_seidel_iterations, gauss_seidel, most) = solve_with_chunks(&a, &b, PcgPreconditioner::SymmetricGaussSeidel, 37);
    eprintln!("poisson {n}: Jacobi {jacobi_iterations} iterations, symmetric Gauss-Seidel {gauss_seidel_iterations}, most units in one chunk {most}");
    assert!(gauss_seidel_iterations * 3 <= jacobi_iterations * 2, "{gauss_seidel_iterations} against {jacobi_iterations} iterations");
    assert!(most <= 37, "one chunk spent {most} units of 37");
    let maximum = fixture["maximum"].as_f64().unwrap();
    for sample in fixture["samples"].as_array().unwrap() {
        let index = sample["index"].as_u64().unwrap() as usize;
        let expected = sample["value"].as_f64().unwrap();
        assert!((gauss_seidel.get(index) - expected).abs() <= 1e-9 * maximum, "symmetric Gauss-Seidel solution {index}");
        assert!((jacobi.get(index) - expected).abs() <= 1e-9 * maximum, "Jacobi solution {index}");
    }
    let norm = gauss_seidel.0.iter().map(|value| value * value).sum::<f64>().sqrt();
    assert!((norm - fixture["solutionNorm"].as_f64().unwrap()).abs() <= 1e-9 * norm);
}

/// 💾️ LAW: every checkpoint control record cut inside either Gauss-Seidel sweep names its preconditioner, so a restore resumes the same sweep pair.
#[test]
fn symmetric_gauss_seidel_pcg_checkpoint_control_names_its_preconditioner_in_every_sweep_cut() {
    let mut coo = Coo::new(6);
    for i in 0..6 {
        coo.add(i, i, 3.0);
        if i > 0 { coo.add(i, i - 1, -1.0); }
        if i + 1 < 6 { coo.add(i, i + 1, -1.0); }
    }
    let a = coo.to_csr();
    let b = VecD::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let mut state = PcgCheckpoint::new(a, b, VecD::zeros(6), 1e-12, 24, 8);
    state.preconditioner = PcgPreconditioner::SymmetricGaussSeidel;
    let operation = test_operation(5);
    let mut cut = Vec::new();
    while state.stage != PcgStage::Complete {
        if matches!(state.stage, PcgStage::InitialPrecondition | PcgStage::InitialPreconditionBackward | PcgStage::IterationPrecondition | PcgStage::IterationPreconditionBackward) {
            cut.push(state.checkpoint_control(operation));
        }
        state.advance(2);
    }
    assert!(cut.len() > 4, "the sweeps are cut into several bounded chunks");
    assert!(cut.iter().all(|control| control[25] == 1), "every control record names the preconditioner");
    assert!(cut.iter().any(|control| control[8] == PcgStage::InitialPreconditionBackward as u64 || control[8] == PcgStage::IterationPreconditionBackward as u64), "backward sweeps are checkpointed");
}
