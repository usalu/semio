from pathlib import Path
import difflib,hashlib,json,runpy
T=Path(__file__).parent
n=runpy.run_path(str(T/"ifc-bcf-storey-name-tests-stage.py"));o=runpy.run_path(str(T/"ifc-bcf-storey-order-stage.py"))
changes=n["changes"].copy();new={}
p=next(x for x in changes if "original-storeys" in str(x));base=p.read_text();assert o["before"]==base and n["d"]["before"]==base
s=changes[p]+o["addition"]
s=s.replace("    phase: u8,\n    offset: usize,\n}\n\nimpl OriginalStoreyName","    phase: u8,\n    offset: usize,\n    prefix: bool,\n}\n\nimpl OriginalStoreyName",1)
a="    pub fn new(snapshot: &ModelSnapshot, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> {\n        if cx.is_cancelled()"
b="    pub fn new(snapshot: &ModelSnapshot, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> { Self::new_inner(snapshot, ordinal, true, cx) }\n\n    fn new_inner(snapshot: &ModelSnapshot, ordinal: usize, prefix: bool, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> {\n        if cx.is_cancelled()"
assert a in s;s=s.replace(a,b,1)
s=s.replace('let capacity = 7usize.checked_add(id.len())','let capacity = (if prefix { 7usize } else { 0 }).checked_add(id.len())',1)
s=s.replace('phase: 0, offset: 0 }))','phase: 0, offset: 0, prefix }))',1)
s=s.replace('            self.phase = 1;\n            return Ok(false);','            self.phase = if self.prefix { 1 } else { 2 };\n            return Ok(false);',1)
key='''
/// 🗝️ Holds one funded storey key until its original caller retires it.
pub struct OriginalStoreyKey {
    text: OriginalStoreyName,
    key: Option<semio_framework_value::retirement::controlled::ControlledRetirement<super::ModelNode>>,
}

impl OriginalStoreyKey {
    /// 🎟️ Admits the key owner before constructing its retained source text.
    pub fn new(snapshot: &ModelSnapshot, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> {
        let Some(text) = OriginalStoreyName::new_inner(snapshot, ordinal, false, cx)? else { return Ok(None); };
        if !cx.charge_retained_item(std::mem::size_of::<Self>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { text, key: None }))
    }

    /// ⏩️ Copies the original ID and admits it to the typed key owner.
    pub fn step(&mut self, snapshot: &ModelSnapshot, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if !self.text.step(snapshot, cx)? { return Ok(false); }
        if self.key.is_some() { return Ok(true); }
        use semio_framework_value::retirement::RetireOwned;
        if !<super::ModelNode as RetireOwned>::controlled_retirement_supported() {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original storey key has no controlled retirement").into());
        }
        let demand = self.text.buffer.take_demand()?;
        let extra = std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<super::ModelNode>>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes.saturating_add(extra) { return Ok(false); }
        if !cx.charge_retained_item(extra, 0, 0)? { return Ok(false); }
        let Some((id, progress)) = self.text.buffer.take(cx.retained_grant())? else { return Ok(false); };
        self.key = Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(super::ModelNode::Storey(id)));
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }

    /// 📖️ Borrows the exact admitted typed key.
    pub fn key(&self) -> Option<&super::ModelNode> { self.key.as_ref().and_then(|owner| owner.original()) }

    /// ♻️ Returns both text and typed key through the original retirement ladder.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if !self.text.close_step(cx)? { return Ok(false); }
        let Some(owner) = self.key.as_mut() else { return Ok(true); };
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<super::ModelNode>>>(), 0, 0)? { return Ok(false); }
        self.key.take();
        Ok(false)
    }
}
'''
s+=key;changes[p]=s
test=next(x for x in changes if "/🧪️tests/" in str(x))
changes[test]+='''
#[semio_framework_async_macros::async_test]
async fn original_storey_key_retains_typed_identity_through_cancellation() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{ModelNode, original_storeys::OriginalStoreyKey};
    let snapshot = demo();
    let (id, _) = snapshot.storeys.get_index(0).expect("demo storey");
    let expected = ModelNode::Storey(id.clone());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(94), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 24);
    caller.audit_heap();
    let mut key = caller.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyKey::new(&snapshot, 0, cx))).unwrap().unwrap().expect("funded state");
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..OWNER_STOCK };
    assert!(!caller.turn(denied, |cx| Ok(key.step(&snapshot, cx))).unwrap().unwrap());
    assert!(key.key().is_none());
    for _ in 0..10000 { if caller.turn(OWNER_STOCK, |cx| Ok(key.step(&snapshot, cx))).unwrap().unwrap() { break; } }
    assert_eq!(key.key(), Some(&expected));
    let replacement = demo();
    assert!(caller.turn(OWNER_STOCK, |cx| Ok(key.step(&replacement, cx))).unwrap().is_err());
    caller.cancel().cancel().await;
    let mut closed = false;
    for _ in 0..10000 { if caller.retirement_turn(OWNER_STOCK, |cx| Ok(key.close_step(cx))).unwrap().unwrap() { closed = true; break; } }
    assert!(closed);
    caller.retire(OWNER_STOCK);
    let mut partial = OriginalJobFixtureCaller::admit(OperationId(95), Generation(1), OWNER_STOCK, || Some(1), 1000, 1 << 24);
    partial.audit_heap();
    let mut key = partial.turn(OWNER_STOCK, |cx| Ok(OriginalStoreyKey::new(&snapshot, 0, cx))).unwrap().unwrap().expect("funded state");
    assert!(!partial.turn(OWNER_STOCK, |cx| Ok(key.step(&snapshot, cx))).unwrap().unwrap());
    assert!(key.key().is_none());
    partial.cancel().cancel().await;
    let mut closed = false;
    for _ in 0..10000 { if partial.retirement_turn(OWNER_STOCK, |cx| Ok(key.close_step(cx))).unwrap().unwrap() { closed = true; break; } }
    assert!(closed);
    partial.retire(OWNER_STOCK);
}
'''
patch=''.join(''.join(difflib.unified_diff(path.read_text().splitlines(True),after.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,after in changes.items())
(T/'🗑️generated'/'ifc-bcf-storey-key-draft.patch').write_text(patch)
manifest={str(path):{"pre":hashlib.sha256(path.read_bytes()).hexdigest(),"post":hashlib.sha256(after.encode()).hexdigest()} for path,after in changes.items()}
(T/'🗑️generated'/'ifc-bcf-storey-key-hashes.json').write_text(json.dumps(manifest,ensure_ascii=False))
print("combined",hashlib.sha256(patch.encode()).hexdigest());print(json.dumps(manifest,ensure_ascii=False))
