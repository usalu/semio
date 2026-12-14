import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),source=join(generated,"zdw-house-markup-converged");
const target=join(generated,"house-issued-bcf-viewpoint");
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
const states=[
 ["Opening","OriginalBcfViewpointOpening"],
 ["Selection","OriginalBcfSelection"],
 ["Visibility","OriginalBcfVisibility"],
 ["Camera","OriginalBcfCamera"],
 ["Clipping","OriginalBcfClipping"],
];
const variants=states.map(([variant,type])=>`    ${variant}(Option<${type}>),`).join("\n");
const commit=states.map(([variant])=>`            BcfViewpointPhase::${variant}(Some(cursor)) => cursor.commit(graph, read, cx),`).join("\n");
const close=states.map(([variant,type])=>`            BcfViewpointPhase::${variant}(cursor) if cursor.is_some() => {
                ${type}::close_slot(cursor, graph, read, cx)?;
                return Ok(false);
            },`).join("\n");
const declaration=`enum BcfViewpointPhase {
${variants}
}

/// 🖼️ Drives one source-bound viewpoint with actual IFC component identities.
pub struct OriginalBcfViewpoint {
    authority: OriginalBcfVersion,
    phase: BcfViewpointPhase,
}

impl OriginalBcfViewpoint {
    pub fn receive(opening: &mut Option<OriginalBcfViewpointOpening>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF viewpoint cancelled").into()); }
        let owner = opening.as_ref().ok_or_else(|| ValueError::invariant("BCF viewpoint opening missing"))?;
        owner.authority.check(graph, read, cx)?;
        if owner.part != 0 || owner.at != 0 || owner.pending.is_some() {
            return Err(ValueError::invariant("BCF viewpoint opening already advanced").into());
        }
        let source = source_binding(read).map_err(ValueError::invariant)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        let revision = owner.authority.revision;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        let authority = OriginalBcfVersion { source, graph: graph.identity, revision, operation: cx.operation(), generation: cx.generation(), parent, at: 0, pending: false };
        Ok(Some(Self { authority, phase: BcfViewpointPhase::Opening(opening.take()) }))
    }

    pub fn prepare(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<u8>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.authority.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF viewpoint cancelled").into()); }
        let next = match &mut self.phase {
            BcfViewpointPhase::Opening(cursor) => {
                let active = cursor.as_mut().ok_or_else(|| ValueError::invariant("BCF viewpoint opening retired"))?;
                if !active.complete() { return active.prepare(graph, read, cx); }
                if active.selection {
                    OriginalBcfSelection::receive(cursor, graph, read, cx)?.map(|owner| BcfViewpointPhase::Selection(Some(owner)))
                } else {
                    OriginalBcfVisibility::receive_opening(cursor, graph, read, cx)?.map(|owner| BcfViewpointPhase::Visibility(Some(owner)))
                }
            },
            BcfViewpointPhase::Selection(cursor) => {
                if let Some(active) = cursor.as_mut().filter(|owner| !owner.complete()) {
                    return active.prepare(graph, read, cx);
                }
                OriginalBcfVisibility::receive_selection(cursor, graph, read, cx)?.map(|owner| BcfViewpointPhase::Visibility(Some(owner)))
            },
            BcfViewpointPhase::Visibility(cursor) => {
                if let Some(active) = cursor.as_mut().filter(|owner| !owner.complete()) {
                    return active.prepare(graph, read, cx);
                }
                OriginalBcfCamera::receive(cursor, graph, read, cx)?.map(|owner| BcfViewpointPhase::Camera(Some(owner)))
            },
            BcfViewpointPhase::Camera(cursor) => {
                if let Some(active) = cursor.as_mut().filter(|owner| !owner.complete()) {
                    return active.prepare(graph, read, cx);
                }
                OriginalBcfClipping::receive(cursor, graph, read, cx)?.map(|owner| BcfViewpointPhase::Clipping(Some(owner)))
            },
            BcfViewpointPhase::Clipping(Some(cursor)) if !cursor.complete() => return cursor.prepare(graph, read, cx),
            BcfViewpointPhase::Clipping(_) => return Ok(None),
        };
        if let Some(next) = next { self.phase = next; }
        Ok(None)
    }

    pub fn commit(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.authority.check(graph, read, cx)?;
        match &mut self.phase {
${commit}
            _ => Err(semio_framework_value::ValueError::invariant("BCF viewpoint byte has no source cursor").into()),
        }
    }

    pub fn needs_retirement(&self) -> bool {
        match &self.phase {
            BcfViewpointPhase::Selection(Some(cursor)) => cursor.needs_retirement(),
            BcfViewpointPhase::Visibility(Some(cursor)) => cursor.needs_retirement(),
            _ => false,
        }
    }

    pub fn retire_lookup(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.authority.check(graph, read, cx)?;
        match &mut self.phase {
            BcfViewpointPhase::Selection(Some(cursor)) => cursor.retire_completed(graph, read, cx),
            BcfViewpointPhase::Visibility(Some(cursor)) => cursor.retire_completed(graph, read, cx),
            _ => Err(semio_framework_value::ValueError::invariant("BCF viewpoint has no product lookup to retire").into()),
        }
    }

    pub fn complete(&self) -> bool {
        matches!(&self.phase, BcfViewpointPhase::Clipping(Some(cursor)) if cursor.complete())
    }

    pub fn close_slot(slot: &mut Option<Self>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(owner) = slot.as_mut() else { return Ok(true); };
        owner.authority.check(graph, read, cx)?;
        match &mut owner.phase {
${close}
            _ => {},
        }
        if !cx.charge_retirement_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(false); }
        *slot = None;
        Ok(true)
    }
}

`;
const test=`        if !missing_case {
            use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{OriginalBcfMarkup, OriginalBcfViewpoint};
            use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;
            let mut markup = caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfMarkup::new(&graph, read, operation.canonical_base_revision, ordinal, cx))).unwrap().unwrap();
            for _ in 0..50_000 {
                let driver = markup.as_mut().unwrap();
                if driver.complete() { break; }
                if driver.needs_retirement() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| Ok(driver.retire_comment(&graph, read, cx))).unwrap().unwrap();
                } else if caller.turn(CLOSE_GRANT, |cx| Ok(driver.prepare(&graph, read, cx))).unwrap().unwrap().is_some() {
                    assert!(caller.turn(CLOSE_GRANT, |cx| Ok(driver.commit(&graph, read, cx))).unwrap().unwrap());
                }
            }
            assert!(markup.as_ref().unwrap().complete());
            let mut opening = caller.turn(CLOSE_GRANT, |cx| Ok(markup.as_mut().unwrap().receive_viewpoint(&graph, read, cx))).unwrap().unwrap();
            assert!(opening.is_some());
            let mut viewpoint = caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfViewpoint::receive(&mut opening, &graph, read, cx))).unwrap().unwrap();
            assert!(opening.is_none());
            let mut actual = Vec::new();
            for _ in 0..500_000 {
                let driver = viewpoint.as_mut().unwrap();
                if driver.complete() { break; }
                if driver.needs_retirement() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| Ok(driver.retire_lookup(&graph, read, cx))).unwrap().unwrap();
                } else if let Some(byte) = caller.turn(CLOSE_GRANT, |cx| Ok(driver.prepare(&graph, read, cx))).unwrap().unwrap() {
                    assert!(caller.turn(CLOSE_GRANT, |cx| Ok(driver.commit(&graph, read, cx))).unwrap().unwrap());
                    actual.push(byte);
                }
            }
            assert!(viewpoint.as_ref().unwrap().complete());
            let mut expected = bcf::document_of(&snapshot);
            let folder = bcf::guid_of("is-1");
            let topic = expected.topics.iter_mut().find(|topic| topic.guid == folder).unwrap();
            let warm_view = &mut topic.viewpoints[0];
            warm_view.selection = guids.clone();
            if !warm_view.exceptions.is_empty() { warm_view.exceptions = guids.clone(); }
            let name = format!("{}/{}.bcfv", folder, warm_view.guid);
            let archive = bcf::write_document(&expected).unwrap();
            let package = semio_framework_deflate::zip_archive::ZipArchive::parse(&archive).unwrap();
            assert_eq!(actual, package.read(&name, 1 << 20).unwrap());
            for _ in 0..1024 {
                if viewpoint.is_none() { break; }
                caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfViewpoint::close_slot(&mut viewpoint, &graph, read, cx))).unwrap().unwrap();
            }
            assert!(viewpoint.is_none());
            assert!(caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfMarkup::close_slot(&mut markup, &graph, read, cx))).unwrap().unwrap());
        }
`;
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"25302e7ca8645081e7bd02e29581b6a8730d4f0428b18dbfa76f3ee8e31d2cf1").toString());
const rows=inventory.filter(([p])=>p.includes("🏙️bim")&&(p.endsWith("/🏗️ifc/🦀️.rs")||p.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs")));
if(rows.length!==2)throw Error("Expected IFC and integration regression");
const outputs:[Row,string][]=[];
for(const [path,live,parent] of rows){
  verified(path,live);
  let body=verified(join(source,"tree",path),parent).toString();
  if(path.endsWith("/🏗️ifc/🦀️.rs")){
    const anchor="/// 📥️ Holds the issued version byte until its paid paged append and source commit both settle.";
    body=replace(body,anchor,declaration+anchor);
  }else{
    const marker="        let mut selection = caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfSelection::new_issued(ordinal, &graph, read, operation.canonical_base_revision, cx)))";
    body=replace(body,marker,test+marker);
    body=replace(body,"        let archive = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::export_bcf(&snapshot).unwrap();",
      "        use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;\n        let archive = bcf::write_document(&bcf::document_of(&snapshot)).unwrap();");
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
