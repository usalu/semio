from pathlib import Path
import difflib,hashlib,json,runpy
T=Path(__file__).parent
d=runpy.run_path(str(T/"ifc-bcf-storey-key-stage.py"));changes=d["changes"].copy();new={}
p=next(x for x in changes if "original-storeys" in str(x));s=changes[p]
a="    byte: usize,\n    result: Option<Ordering>,\n}\n\nimpl OriginalStoreyOrder"
b="    byte: usize,\n    same_building: bool,\n    result: Option<Ordering>,\n}\n\nimpl OriginalStoreyOrder"
assert a in s;s=s.replace(a,b,1)
a="        if self.phase == 0 { self.phase = 1; self.byte = 0; return Ok(None); }"
b="        if self.phase == 0 { self.same_building = true; self.phase = 1; self.byte = 0; return Ok(None); }"
assert a in s;s=s.replace(a,b,1)
row='''
/// 🧱️ Retains one real storey graph row and its closest authored predecessor.
pub struct OriginalStoreyRow {
    source: usize,
    ordinal: usize,
    identity: (u64, u64, usize, usize, Option<u64>, u64, usize),
    scan: usize,
    parent: Option<usize>,
    compare: OriginalStoreyOrder,
    phase: u8,
    name: Option<OriginalStoreyName>,
    key: Option<OriginalStoreyKey>,
}

impl OriginalStoreyRow {
    /// 🎟️ Admits an empty row without allocating its later name or key.
    pub fn new(snapshot: &ModelSnapshot, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(InferenceError::Cancelled.into()); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        snapshot.storeys.get_index(ordinal).ok_or_else(|| ValueError::invariant("original storey row ordinal missing"))?;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if !cx.charge_retained_item(std::mem::size_of::<Self>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { source: std::ptr::from_ref(snapshot) as usize, ordinal, identity, scan: 0, parent: None, compare: Default::default(), phase: 0, name: None, key: None }))
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), InferenceWorkFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if identity != self.identity { return Err(ValueError::invariant("original storey row caller changed").into()); }
        Ok(())
    }

    /// ⏩️ Scans the real storey stacking and funds both row owners in bounded turns.
    pub fn step(&mut self, snapshot: &ModelSnapshot, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(InferenceError::Cancelled.into()); }
        self.validate(cx)?;
        if self.source != std::ptr::from_ref(snapshot) as usize { return Err(ValueError::invariant("original storey row snapshot changed").into()); }
        if self.phase == 4 { return Ok(true); }
        if self.phase < 2 && self.scan >= snapshot.storeys.len() {
            if !cx.charge_work_unit() { return Ok(false); }
            self.phase = 2;
            return Ok(false);
        }
        if self.phase == 0 {
            let Some(order) = self.compare.step(snapshot, self.scan, self.ordinal, cx)? else { return Ok(false); };
            if !cx.charge_work_unit() { return Ok(false); }
            let (_, candidate) = snapshot.storeys.get_index(self.scan).ok_or_else(|| ValueError::invariant("original candidate missing"))?;
            let (_, target) = snapshot.storeys.get_index(self.ordinal).ok_or_else(|| ValueError::invariant("original target missing"))?;
            let eligible = self.compare.same_building && (candidate.level < 0) == (target.level < 0) && order == Ordering::Less;
            self.compare = Default::default();
            if !eligible { self.scan += 1; } else if self.parent.is_none() { self.parent = Some(self.scan); self.scan += 1; } else { self.phase = 1; }
            return Ok(false);
        }
        if self.phase == 1 {
            let parent = self.parent.ok_or_else(|| ValueError::invariant("original parent candidate missing"))?;
            let Some(order) = self.compare.step(snapshot, parent, self.scan, cx)? else { return Ok(false); };
            if !cx.charge_work_unit() { return Ok(false); }
            if order == Ordering::Less { self.parent = Some(self.scan); }
            self.compare = Default::default();
            self.scan += 1;
            self.phase = 0;
            return Ok(false);
        }
        if self.phase == 2 {
            if self.name.is_none() { self.name = OriginalStoreyName::new(snapshot, self.ordinal, cx)?; return Ok(false); }
            if !self.name.as_mut().expect("name retained").step(snapshot, cx)? { return Ok(false); }
            if !cx.charge_work_unit() { return Ok(false); }
            self.phase = 3;
            return Ok(false);
        }
        if self.key.is_none() { self.key = OriginalStoreyKey::new(snapshot, self.ordinal, cx)?; return Ok(false); }
        if !self.key.as_mut().expect("key retained").step(snapshot, cx)? { return Ok(false); }
        if !cx.charge_work_unit() { return Ok(false); }
        self.phase = 4;
        Ok(true)
    }

    /// 📖️ Borrows only a fully materialized row and its original predecessor ordinal.
    pub fn row(&self) -> Option<(&str, &super::ModelNode, Option<usize>)> {
        if self.phase != 4 { return None; }
        Some((self.name.as_ref()?.name()?, self.key.as_ref()?.key()?, self.parent))
    }

    /// ♻️ Returns child owners in reverse construction order even after cancellation.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        self.validate(cx)?;
        if let Some(key) = self.key.as_mut() {
            if !key.close_step(cx)? { return Ok(false); }
            if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<OriginalStoreyKey>>(), 0, 0)? { return Ok(false); }
            self.key.take();
            return Ok(false);
        }
        if let Some(name) = self.name.as_mut() {
            if !name.close_step(cx)? { return Ok(false); }
            if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<OriginalStoreyName>>(), 0, 0)? { return Ok(false); }
            self.name.take();
            return Ok(false);
        }
        Ok(true)
    }
}
'''
s+=row;changes[p]=s
test=next(x for x in changes if "/🧪️tests/" in str(x))
changes[test]+='''
#[semio_framework_async_macros::async_test]
async fn original_storey_rows_match_authored_stacking_and_retire_on_cancel() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{ModelNode, original_storeys::OriginalStoreyRow};
    use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::stackings;
    let snapshot = demo();
    let expected = stackings(&snapshot);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(96), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 26);
    caller.audit_heap();
    for ordinal in 0..snapshot.storeys.len() {
        let (id, _) = snapshot.storeys.get_index(ordinal).unwrap();
        let mut row = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyRow::new(&snapshot, ordinal, cx))).unwrap().unwrap().expect("funded row");
        for _ in 0..100000 { if caller.turn(OWNER_STOCK, |cx| Ok(row.step(&snapshot, cx))).unwrap().unwrap() { break; } }
        let (name, key, parent) = row.row().expect("complete row");
        let expected_parent = expected.iter().find(|(row, _)| row == id).unwrap().1.as_ref().map(String::as_str);
        assert_eq!(name, format!("storey:{id}"));
        assert_eq!(key, &ModelNode::Storey(id.clone()));
        assert_eq!(parent.map(|ordinal| snapshot.storeys.get_index(ordinal).unwrap().0.as_str()), expected_parent);
        let mut closed = false;
        for _ in 0..100000 { if caller.retirement_turn(OWNER_STOCK, |cx| Ok(row.close_step(cx))).unwrap().unwrap() { closed = true; break; } }
        assert!(closed);
    }
    let mut row = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyRow::new(&snapshot, 0, cx))).unwrap().unwrap().expect("funded row");
    assert!(!caller.turn(OWNER_STOCK, |cx| Ok(row.step(&snapshot, cx))).unwrap().unwrap());
    caller.cancel().cancel().await;
    let mut closed = false;
    for _ in 0..100000 { if caller.retirement_turn(OWNER_STOCK, |cx| Ok(row.close_step(cx))).unwrap().unwrap() { closed = true; break; } }
    assert!(closed);
    caller.retire(OWNER_STOCK);
}
'''
fixture=test.parent/'🧫️fixtures'/'🔣️.json'
assert not fixture.exists()
new[fixture]=(T/'ifc-bcf-storey-row-vectors.json').read_text()
changes[test]+='''
#[test]
fn original_storey_row_matches_neutral_predecessor_fixture() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{ModelNode, original_storeys::OriginalStoreyRow};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Storey;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut snapshot = demo();
    snapshot.storeys = Default::default();
    for row in fixture["rows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        snapshot.storeys.cold_insert(id.into(), Storey { building: row["building"].as_str().unwrap().into(), name: id.into(), level: row["level"].as_i64().unwrap() as i32, height: 3.0, cut_height: None });
    }
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 26);
    caller.audit_heap();
    for expected in fixture["rows"].as_array().unwrap() {
        let id = expected["id"].as_str().unwrap();
        let ordinal = (0..snapshot.storeys.len()).find(|&at| snapshot.storeys.get_index(at).unwrap().0 == id).unwrap();
        let mut row = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyRow::new(&snapshot, ordinal, cx))).unwrap().unwrap().expect("funded row");
        for _ in 0..100000 { if caller.turn(OWNER_STOCK, |cx| Ok(row.step(&snapshot, cx))).unwrap().unwrap() { break; } }
        let (name, key, parent) = row.row().expect("complete row");
        assert_eq!(name, format!("storey:{id}"));
        assert_eq!(key, &ModelNode::Storey(id.into()));
        assert_eq!(parent.map(|at| snapshot.storeys.get_index(at).unwrap().0.as_str()), expected["parent"].as_str());
        let mut closed = false;
        for _ in 0..100000 { if caller.retirement_turn(OWNER_STOCK, |cx| Ok(row.close_step(cx))).unwrap().unwrap() { closed = true; break; } }
        assert!(closed);
    }
    caller.retire(OWNER_STOCK);
}
'''
patch=''.join(''.join(difflib.unified_diff((path.read_text() if path.exists() else "").splitlines(True),after.splitlines(True),fromfile=('a/'+str(path) if path.exists() else '/dev/null'),tofile='b/'+str(path))) for path,after in {**changes,**new}.items())
(T/'🗑️generated'/'ifc-bcf-storey-row-draft.patch').write_text(patch)
manifest={str(path):{"pre":hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None,"post":hashlib.sha256(after.encode()).hexdigest()} for path,after in {**changes,**new}.items()}
(T/'🗑️generated'/'ifc-bcf-storey-row-hashes.json').write_text(json.dumps(manifest,ensure_ascii=False))
print("combined",hashlib.sha256(patch.encode()).hexdigest());print(json.dumps(manifest,ensure_ascii=False))
