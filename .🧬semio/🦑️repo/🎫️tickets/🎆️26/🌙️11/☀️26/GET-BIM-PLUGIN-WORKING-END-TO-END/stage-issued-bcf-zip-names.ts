import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),source=join(generated,"zec-house-zip-and-material"),target=join(generated,"house-bcf-funded-names");
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function replace(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected transition scope for "+before);
  return body.replace(before,()=>after);
}
const rust=`const BCF_MEMBER_NAME_LIMIT: usize = 36 + 1 + 36 + 5;

/// 🏷️ Builds the original ZIP member name from the GUID bytes produced by its own BCF cursors.
pub struct OriginalBcfZipName {
    authority: OriginalBcfVersion,
    bytes: [u8; BCF_MEMBER_NAME_LIMIT],
    len: usize,
    text: Option<String>,
    backing: Option<std::sync::Arc<std::mem::MaybeUninit<String>>>,
    retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<String>>,
    published: bool,
}

impl OriginalBcfZipName {
    pub fn version(graph: &IfcExportDocument, read: &IfcSnapshotRead, revision: [u8; 32], cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        Self::new(graph, read, revision, None, None, cx)
    }

    pub fn markup(owner: &OriginalBcfPagedMarkup, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        owner.authority.check(graph, read, cx)?;
        if !owner.complete() { return Err(ValueError::invariant("BCF paged markup incomplete").into()); }
        let topic = owner.markup.as_ref().and_then(|markup| markup.topic_guid.as_ref())
            .ok_or_else(|| ValueError::invariant("BCF markup topic GUID missing"))?;
        Self::new(graph, read, owner.authority.revision, Some(topic), None, cx)
    }

    pub fn viewpoint(owner: &OriginalBcfPagedViewpoint, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        owner.authority.check(graph, read, cx)?;
        if !owner.complete() { return Err(ValueError::invariant("BCF paged viewpoint incomplete").into()); }
        let viewpoint = owner.viewpoint.as_ref().ok_or_else(|| ValueError::invariant("BCF viewpoint identity missing"))?;
        let topic = viewpoint.topic_guid.as_ref().ok_or_else(|| ValueError::invariant("BCF viewpoint topic GUID missing"))?;
        Self::new(graph, read, owner.authority.revision, Some(topic), Some(&viewpoint.guid), cx)
    }

    fn new(graph: &IfcExportDocument, read: &IfcSnapshotRead, revision: [u8; 32], topic: Option<&[u8; 36]>, viewpoint: Option<&[u8; 36]>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF ZIP member name cancelled").into()); }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        if graph.schema != Schema::Ifc4 || !read.commit_authority_matches(cx.generation().0, revision) {
            return Err(ValueError::invariant("BCF ZIP name source authority changed").into());
        }
        let source = source_binding(read).map_err(ValueError::invariant)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        let mut bytes = [0; BCF_MEMBER_NAME_LIMIT];
        let len = match (topic, viewpoint) {
            (Some(topic), Some(viewpoint)) => {
                bytes[..36].copy_from_slice(topic);
                bytes[36] = b'/';
                bytes[37..73].copy_from_slice(viewpoint);
                bytes[73..].copy_from_slice(b".bcfv");
                BCF_MEMBER_NAME_LIMIT
            },
            (Some(topic), None) => {
                bytes[..36].copy_from_slice(topic);
                bytes[36..47].copy_from_slice(b"/markup.bcf");
                47
            },
            (None, None) => {
                bytes[..BCF_VERSION_NAME.len()].copy_from_slice(BCF_VERSION_NAME.as_bytes());
                BCF_VERSION_NAME.len()
            },
            (None, Some(_)) => return Err(ValueError::invariant("BCF viewpoint name has no topic").into()),
        };
        let authority = OriginalBcfVersion { source, graph: graph.identity, revision, operation: cx.operation(), generation: cx.generation(), parent, at: 0, pending: false };
        Ok(Some(Self { authority, bytes, len, text: None, backing: None, retirement: None, published: false }))
    }

    pub fn advance(&mut self, out: &mut Option<std::sync::Arc<String>>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retirement::allocation_return::{publish_uninitialized_arc_from, try_uninitialized_arc_into};
        self.authority.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF ZIP member name cancelled").into()); }
        if self.published { return Ok(true); }
        if out.is_some() || self.retirement.is_some() { return Err(ValueError::invariant("BCF ZIP member name destination unavailable").into()); }
        let grant = cx.retained_grant();
        if self.text.is_none() {
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<Option<String>>() || grant.maximum_capacity_bytes < self.len || grant.maximum_depth == 0 {
                return Ok(false);
            }
            let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())); }
                let text = semio_framework_value::retained_clone::allocation::backing::allocate_exact_string(self.len)?;
                let capacity = text.capacity();
                self.text = Some(text);
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: size_of::<Option<String>>(), retained_capacity_bytes: capacity, ..Default::default()
                }))
            })? else { return Ok(false); };
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
            return Ok(false);
        }
        let text = self.text.as_mut().expect("checked BCF ZIP name");
        if text.len() < self.len {
            if !cx.charge_retained_item(size_of::<u8>(), 0, 0)? { return Ok(false); }
            text.push(char::from(self.bytes[text.len()]));
            return Ok(false);
        }
        if self.backing.is_none() {
            let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| try_uninitialized_arc_into(&mut self.backing, effect))? else { return Ok(false); };
            if turn.work != work { return Err(ValueError::invariant("BCF ZIP name backing work changed").into()); }
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(false);
        }
        let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| {
            let result = publish_uninitialized_arc_from(&mut self.backing, &mut self.text, out, effect);
            if out.is_some() { self.published = true; }
            result
        })? else { return Ok(false); };
        if turn.work != work { return Err(ValueError::invariant("BCF ZIP name publication work changed").into()); }
        semio_framework_job::receive_original_retained_work(cx, turn)?;
        Ok(self.published)
    }

    pub fn close_slot(slot: &mut Option<Self>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::retirement::allocation_return::{release_uninitialized_arc_from, uninitialized_arc_release_demand};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let Some(owner) = slot.as_mut() else { return Ok(true); };
        owner.authority.check(graph, read, cx)?;
        if owner.backing.is_some() {
            let demand = uninitialized_arc_release_demand(&owner.backing);
            semio_framework_job::close_original_effect_step(cx, demand, |effect| release_uninitialized_arc_from(&mut owner.backing, effect).result)?;
            return Ok(false);
        }
        if owner.text.is_some() && owner.retirement.is_none() {
            if !cx.charge_retirement_retained_item(size_of::<Option<ControlledRetirement<String>>>(), 0, 0)? { return Ok(false); }
            owner.retirement = Some(ControlledRetirement::retain(owner.text.take().expect("checked BCF ZIP name")));
            return Ok(false);
        }
        if let Some(retirement) = owner.retirement.as_mut() {
            if !retirement.terminal_is_empty() {
                let demand = retirement.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(effect.grant().maximum_copy_bytes, effect))?;
                return Ok(false);
            }
            if !cx.charge_retirement_retained_item(size_of::<Option<ControlledRetirement<String>>>(), 0, 0)? { return Ok(false); }
            owner.retirement = None;
            return Ok(false);
        }
        if !cx.charge_retirement_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(false); }
        *slot = None;
        Ok(true)
    }
}

`;
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"6708748952cf396eec7d9f9ab345b4b50248c6f991cdc470cc6932cf5fe607c7").toString());
const rows=inventory.filter(([p])=>p.includes("🏙️bim")&&(p.endsWith("/🏗️ifc/🦀️.rs")||p.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs")));
if(rows.length!==2)throw Error("Expected IFC and integration regression");
const outputs:[Row,string][]=[];
for(const [path,live,parent] of rows){
  verified(path,live);
  let body=verified(join(source,"tree",path),parent).toString();
  if(path.endsWith("/🏗️ifc/🦀️.rs")){
    const anchor="type BcfMemberBytes =";
    body=replace(body,anchor,rust+anchor);
  }else{
    body=replace(body,
      "                    let original_name = std::sync::Arc::new(name.clone());\n                    let mut exact_name = Some(original_name.clone());",
      `                    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::OriginalBcfZipName;
                    let mut naming = local.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfZipName::viewpoint(paged.as_ref().unwrap(), &graph, read, cx))).unwrap().unwrap();
                    let mut exact_name = None;
                    assert!(!local.turn(denied, |cx| Ok(naming.as_mut().unwrap().advance(&mut exact_name, &graph, read, cx))).unwrap().unwrap());
                    for _ in 0..1024 {
                        if local.turn(CLOSE_GRANT, |cx| Ok(naming.as_mut().unwrap().advance(&mut exact_name, &graph, read, cx))).unwrap().unwrap() { break; }
                    }
                    assert_eq!(exact_name.as_deref(), Some(&name));
                    assert!(local.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfZipName::close_slot(&mut naming, &graph, read, cx))).unwrap().unwrap());`);
  }
  outputs.push([[path,live,parent,hash(body)],body]);
}
const pending=mkdtempSync(target+"-");
for(const [[p],body] of outputs){
  const out=join(pending,"tree",p);
  mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
}
const manifest=JSON.stringify(outputs.map(([row])=>row))+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:outputs.length}));
