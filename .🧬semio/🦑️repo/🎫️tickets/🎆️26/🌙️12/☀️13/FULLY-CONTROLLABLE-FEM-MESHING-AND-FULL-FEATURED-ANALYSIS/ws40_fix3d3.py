f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
i=s.index("/// 🧠️ LAW: a load edited while the static solve runs")
j=s.index("/// 🧠️ LAW: the Enabled toggle")
new='''/// 🧠️ LAW: a load edited while the static solve runs is accepted, supersedes the solve (its job is cancelled and retired, a new one starts for the new revision) and the results settle on the document that carries the new load. The 3D results scene is not numeric, so the law reads the document, the job ledger and the settled caption.
#[semio_framework_async_macros::async_test]
async fn a_load_edited_while_the_static_solve_runs_settles_on_the_new_load_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    settle(&mut app, &mut drivers, &mut seen, "the baseline solve").await;
    edit(&mut app, &mut drivers, &mut seen, load("Ty"), 5).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the static solve is in flight when the second edit lands");
    let started = seen.iter().filter(|entry| entry.starts_with("spawn:")).count();
    dispatch_unsettled(&mut app, load("Tx")).await;
    let json = settle(&mut app, &mut drivers, &mut seen, "the re-solve").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded solve is cancelled and retired");
    assert!(seen.iter().filter(|entry| entry.starts_with("spawn:")).count() > started, "a new solve starts for the new revision: {seen:?}");
    let snapshot = app.snapshot().expect("snapshot");
    let dof = snapshot.load_cases.iter().find(|case| case.id == "dead").and_then(|case| case.loads.first()).map(|load| format!("{load:?}")).unwrap_or_default();
    assert!(dof.contains("Tx"), "the document carries the last load edit: {dof}");
    assert!(json.contains("Case: dead") && !json.contains("Preparing") && !json.contains("queued"), "the results settle: {json}");
}

'''
s=s[:i]+new+s[j:]
open(f,'w',encoding='utf-8').write(s)
