from pathlib import Path
import difflib,hashlib,json,runpy
T=Path(__file__).parent
d=runpy.run_path(str(T/"ifc-bcf-storey-name-stage.py"))
changes=d["changes"].copy();new={}
p=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧳️instance/🧪️tests/🔬️unit/🦀️.rs")
before=p.read_text()
addition='''
#[test]
fn original_storey_name_keeps_its_owner_through_denial_and_close() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::original_storeys::OriginalStoreyName;
    let snapshot = demo();
    let (id, _) = snapshot.storeys.get_index(0).expect("demo storey");
    let expected = format!("storey:{id}");
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 24);
    caller.audit_heap();
    let mut name = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyName::new(&snapshot, 0, cx))).unwrap().unwrap().expect("funded state");
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..OWNER_STOCK };
    assert!(!caller.turn(denied, |cx| Ok(name.step(&snapshot, cx))).unwrap().unwrap());
    assert!(name.name().is_none());
    for _ in 0..10000 {
        if caller.turn(OWNER_STOCK, |cx| Ok(name.step(&snapshot, cx))).unwrap().unwrap() { break; }
    }
    assert_eq!(name.name(), Some(expected.as_str()));
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(92), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 24);
    assert!(foreign.retirement_turn(OWNER_STOCK, |cx| Ok(name.close_step(cx))).unwrap().is_err());
    foreign.retire(OWNER_STOCK);
    let mut closed = false;
    for _ in 0..10000 {
        if caller.retirement_turn(OWNER_STOCK, |cx| Ok(name.close_step(cx))).unwrap().unwrap() { closed = true; break; }
    }
    assert!(closed);
    caller.retire(OWNER_STOCK);
}

#[semio_framework_async_macros::async_test]
async fn original_storey_name_closes_after_partial_construction() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::original_storeys::OriginalStoreyName;
    let snapshot = demo();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(93), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 24);
    caller.audit_heap();
    let mut name = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyName::new(&snapshot, 0, cx))).unwrap().unwrap().expect("funded state");
    assert!(!caller.turn(OWNER_STOCK, |cx| Ok(name.step(&snapshot, cx))).unwrap().unwrap());
    assert!(!caller.turn(OWNER_STOCK, |cx| Ok(name.step(&snapshot, cx))).unwrap().unwrap());
    assert!(name.name().is_none());
    let replacement = demo();
    assert!(caller.turn(OWNER_STOCK, |cx| Ok(name.step(&replacement, cx))).unwrap().is_err());
    caller.cancel().cancel().await;
    let mut closed = false;
    for _ in 0..10000 {
        if caller.retirement_turn(OWNER_STOCK, |cx| Ok(name.close_step(cx))).unwrap().unwrap() { closed = true; break; }
    }
    assert!(closed);
    caller.retire(OWNER_STOCK);
}
'''
after=before+addition;changes[p]=after
patch=''.join(''.join(difflib.unified_diff((path.read_text()).splitlines(True),text.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,text in changes.items())
out=T/'🗑️generated'/'ifc-bcf-storey-name-with-tests-draft.patch';out.write_text(patch)
manifest={str(path):{"pre":hashlib.sha256(path.read_bytes()).hexdigest(),"post":hashlib.sha256(text.encode()).hexdigest()} for path,text in changes.items()}
(T/"🗑️generated"/"ifc-bcf-storey-name-with-tests-hashes.json").write_text(json.dumps(manifest,ensure_ascii=False))
print("combined",hashlib.sha256(patch.encode()).hexdigest(),"test-pre",manifest[str(p)]["pre"],"test-post",manifest[str(p)]["post"])
