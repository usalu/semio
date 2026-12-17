//! 🔀️ Laws of the example switch: every owner of the example a session leaves is retired, so the next example solves in the memory the previous one freed. See [`semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example`].

use super::*;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;

fn demo() -> Doc { Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo")) }

fn house() -> Doc {
    Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(include_str!("../../../../../🖼️assets/🏠️house/🗣️.dsl.semio")).expect("house parses"))
}

fn live() -> isize { semio_framework_trace::retained_heap_bytes_on_this_thread() }

/// 🏠️ One finished analysis of a session: the numerical child and the solver view it published, held until the example is replaced.
struct Held {
    child: Fem3dNumericalChild,
    fields: Fem3dSolverView,
    backing: Fem3dBackingCredit,
    caller: semio_framework_job::OriginalJobFixtureCaller,
    bank: RetainedCloneGrant,
}

/// ⏱️ Drives a fresh numerical child over `doc` to its terminal stage and keeps every owner it holds.
fn analyse(doc: &Doc, request: Fem3dResultRequest, limit: usize) -> Held {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.request = request;
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    caller.renew_each_turn(100_000, 1 << 40);
    let (mut terminal, mut turns) = (false, 0usize);
    while !terminal && turns < limit {
        turns += 1;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        terminal = outcome.expect("the numerical turn ran").unwrap_or_else(|fault| panic!("{:?}: {fault:?}", child.stage));
    }
    assert!(terminal, "the analysis settles within {limit} turns");
    Held { child, fields, backing, caller, bank }
}

/// 🧹️ Closes every owner of `held` through the production close lanes, the child first and the solver view after it.
fn retire(mut held: Held) {
    for _ in 0..20_000_000 { if close_with(&mut held.caller, &mut held.child, TEST_GRANT).0 { break; } }
    assert!(held.child.terminal_is_empty(), "the child closes to its exact terminal");
    loop {
        let (closed, items, bytes) = held.fields.close_step(MOUNTED_ANALYSIS_BACKING_BYTES);
        assert!(held.backing.release(items, bytes));
        if closed { break; }
    }
    assert!(held.backing.terminal_is_empty());
    held.caller.retire(held.bank);
}

/// 📏️ Live heap bytes after each step of one session: House with every analysis, then the Demo.
#[test]
fn ws42_probe_live_heap_across_the_example_switch() {
    #[allow(unused_unsafe)]
    unsafe { std::env::set_var("WS42_KEEP", "1"); }
    let base = live();
    let mib = |value: isize| (value - base) as f64 / 1048576.0;
    let house = house();
    eprintln!("[WS42] house loaded {:.1} MiB", mib(live()));
    for (name, request, limit) in [("static", Fem3dResultRequest::default(), 200_000), ("modal", Fem3dResultRequest { mode: Some(0), ..Fem3dResultRequest::default() }, 400_000), ("buckling", Fem3dResultRequest { buckling: Some(0), ..Fem3dResultRequest::default() }, 400_000)] {
        semio_framework_trace::reset_heap_peak_on_this_thread();
        let held = analyse(&house, request, limit);
        eprintln!("[WS42] house {name} settled live {:.1} MiB peak {:.1} MiB", mib(live()), mib(semio_framework_trace::peak_heap_bytes_on_this_thread()));
        retire(held);
        eprintln!("[WS42] house {name} closed live {:.1} MiB", mib(live()));
    }
    drop(house);
    eprintln!("[WS42] house dropped live {:.1} MiB", mib(live()));
    let demo = demo();
    let held = analyse(&demo, Fem3dResultRequest::default(), 5_000);
    eprintln!("[WS42] demo static settled live {:.1} MiB", mib(live()));
    retire(held);
    drop(demo);
    eprintln!("[WS42] demo closed live {:.1} MiB", mib(live()));
}
