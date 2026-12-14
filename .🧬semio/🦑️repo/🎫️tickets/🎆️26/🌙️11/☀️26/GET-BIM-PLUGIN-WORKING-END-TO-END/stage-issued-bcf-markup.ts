import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),source=join(generated,"zdu-house-first-material");
const target=join(generated,"house-issued-bcf-markup");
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
const leaf=[
 ["Priority","OriginalBcfPrioritySuffix","Labels","OriginalBcfLabels"],
 ["Labels","OriginalBcfLabels","Creation","OriginalBcfCreationDate"],
 ["Creation","OriginalBcfCreationDate","Tail","OriginalBcfTopicTail"],
 ["Tail","OriginalBcfTopicTail","TopicEnd","OriginalBcfTopicClose"],
 ["TopicEnd","OriginalBcfTopicClose","Comment","OriginalBcfFirstComment"],
 ["CommentDate","OriginalBcfCommentDate","CommentText","OriginalBcfCommentText"],
 ["CommentText","OriginalBcfCommentText","CommentEnd","OriginalBcfCommentClose"],
 ["CommentEnd","OriginalBcfCommentClose","CommentSeed","OriginalBcfCommentSeed"],
 ["Reference","OriginalBcfViewpointReference","MarkupEnd","OriginalBcfMarkupClose"],
];
const simple=new Map<string,string>([["Comment","OriginalBcfFirstComment"],["CommentSeed","OriginalBcfCommentSeed"],["MarkupEnd","OriginalBcfMarkupClose"],...leaf.map(([name,type]):[string,string]=>[name,type])]);
const types=[...simple.entries()].map(([name,type])=>`    ${name}(Option<${type}>),`).join("\n");
const nextLeaf=leaf.map(([name,,next,receiver])=>`
            BcfMarkupPhase::${name}(cursor) => {
                if let Some(active) = cursor.as_mut().filter(|owner| !owner.complete()) {
                    return active.prepare(graph, read, cx);
                }
                ${receiver}::receive(cursor, graph, read, cx)?
                    .map(|owner| BcfMarkupPhase::${next}(Some(owner)))
            },`).join("");
const commitLeaf=[...simple.entries()].filter(([name])=>name!=="CommentSeed").map(([name])=>`
            BcfMarkupPhase::${name}(Some(cursor)) => cursor.commit(graph, read, cx),`).join("");
const retireLeaf=[...simple.entries()].map(([name,type])=>`
            BcfMarkupPhase::${name}(cursor) if cursor.is_some() => {
                ${type}::close_slot(cursor, graph, read, cx)?;
                return Ok(false);
            },`).join("");
const declaration=`enum BcfMarkupPhase {
    Opening { header: Option<OriginalBcfHeader>, title: Option<OriginalBcfTextField> },
    Prefix { cursor: Option<OriginalBcfTopicPrefix>, priority: Option<OriginalBcfTextField> },
${types}
}

/// 🗂️ Drives the authored BCF topic markup and retains the predecessor required by its viewpoint.
pub struct OriginalBcfMarkup {
    authority: OriginalBcfVersion,
    ordinal: usize,
    phase: BcfMarkupPhase,
}

impl OriginalBcfMarkup {
    pub fn new(graph: &IfcExportDocument, read: &IfcSnapshotRead, revision: [u8; 32], ordinal: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF markup cancelled").into()); }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        if graph.schema != Schema::Ifc4 || !read.commit_authority_matches(cx.generation().0, revision) {
            return Err(ValueError::invariant("BCF markup source authority changed").into());
        }
        let model = read.try_get().ok_or_else(|| ValueError::invariant("BCF source retired"))?;
        if model.issues.get_index(ordinal).is_none() {
            return Err(ValueError::invariant("BCF topic ordinal absent").into());
        }
        let source = source_binding(read).map_err(ValueError::invariant)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        let authority = OriginalBcfVersion { source, graph: graph.identity, revision, operation: cx.operation(), generation: cx.generation(), parent, at: 0, pending: false };
        Ok(Some(Self { authority, ordinal, phase: BcfMarkupPhase::Opening { header: None, title: None } }))
    }

    pub fn prepare(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<u8>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.authority.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF markup cancelled").into()); }
        let revision = self.authority.revision;
        let ordinal = self.ordinal;
        let next = match &mut self.phase {
            BcfMarkupPhase::Opening { header, title } => {
                if header.is_none() {
                    *header = OriginalBcfHeader::new(graph, read, revision, ordinal, cx)?;
                    return Ok(None);
                }
                if title.is_none() {
                    *title = OriginalBcfTextField::new(graph, read, revision, ordinal, BcfTextFieldKind::Title, cx)?;
                    return Ok(None);
                }
                OriginalBcfTopicPrefix::receive(header, title, graph, read, cx)?
                    .map(|owner| BcfMarkupPhase::Prefix { cursor: Some(owner), priority: None })
            },
            BcfMarkupPhase::Prefix { cursor, priority } => {
                if let Some(active) = cursor.as_mut().filter(|owner| !owner.complete()) {
                    return active.prepare(graph, read, cx);
                }
                if priority.is_none() {
                    *priority = OriginalBcfTextField::new(graph, read, revision, ordinal, BcfTextFieldKind::Priority, cx)?;
                    return Ok(None);
                }
                OriginalBcfPrioritySuffix::receive(cursor, priority, graph, read, cx)?
                    .map(|owner| BcfMarkupPhase::Priority(Some(owner)))
            },${nextLeaf}
            BcfMarkupPhase::Comment(cursor) => {
                let active = cursor.as_mut().ok_or_else(|| ValueError::invariant("BCF markup selector retired"))?;
                if !active.complete() { return active.prepare(graph, read, cx); }
                if active.selected_index().is_some() {
                    OriginalBcfCommentDate::receive(cursor, graph, read, cx)?
                        .map(|owner| BcfMarkupPhase::CommentDate(Some(owner)))
                } else {
                    OriginalBcfViewpointReference::receive(cursor, graph, read, cx)?
                        .map(|owner| BcfMarkupPhase::Reference(Some(owner)))
                }
            },
            BcfMarkupPhase::CommentSeed(cursor) => {
                if !cursor.as_ref().is_some_and(OriginalBcfCommentSeed::ready) { return Ok(None); }
                OriginalBcfFirstComment::receive_next(cursor, graph, read, cx)?
                    .map(|owner| BcfMarkupPhase::Comment(Some(owner)))
            },
            BcfMarkupPhase::MarkupEnd(Some(cursor)) if !cursor.complete() => return cursor.prepare(graph, read, cx),
            BcfMarkupPhase::MarkupEnd(_) => return Ok(None),
        };
        if let Some(next) = next { self.phase = next; }
        Ok(None)
    }

    pub fn commit(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.authority.check(graph, read, cx)?;
        match &mut self.phase {
            BcfMarkupPhase::Prefix { cursor: Some(cursor), .. } => cursor.commit(graph, read, cx),${commitLeaf}
            _ => Err(semio_framework_value::ValueError::invariant("BCF markup byte has no source cursor").into()),
        }
    }

    pub fn needs_retirement(&self) -> bool {
        matches!(&self.phase, BcfMarkupPhase::CommentSeed(Some(seed)) if !seed.ready())
    }

    pub fn retire_comment(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.authority.check(graph, read, cx)?;
        match &mut self.phase {
            BcfMarkupPhase::CommentSeed(Some(seed)) => seed.retire_previous(graph, read, cx),
            _ => Err(semio_framework_value::ValueError::invariant("BCF markup has no comment to retire").into()),
        }
    }

    pub fn complete(&self) -> bool {
        matches!(&self.phase, BcfMarkupPhase::MarkupEnd(Some(cursor)) if cursor.complete())
    }

    pub fn receive_viewpoint(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<OriginalBcfViewpointOpening>, semio_framework_job::OriginalTurnFailure> {
        self.authority.check(graph, read, cx)?;
        let BcfMarkupPhase::MarkupEnd(close) = &mut self.phase else {
            return Err(semio_framework_value::ValueError::invariant("BCF markup incomplete").into());
        };
        OriginalBcfViewpointOpening::receive(close, graph, read, cx)
    }

    pub fn close_slot(slot: &mut Option<Self>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(owner) = slot.as_mut() else { return Ok(true); };
        owner.authority.check(graph, read, cx)?;
        match &mut owner.phase {
            BcfMarkupPhase::Opening { header, .. } if header.is_some() => {
                OriginalBcfHeader::close_slot(header, graph, read, cx)?;
                return Ok(false);
            },
            BcfMarkupPhase::Opening { title, .. } if title.is_some() => {
                OriginalBcfTextField::close_slot(title, graph, read, cx)?;
                return Ok(false);
            },
            BcfMarkupPhase::Prefix { cursor, .. } if cursor.is_some() => {
                OriginalBcfTopicPrefix::close_slot(cursor, graph, read, cx)?;
                return Ok(false);
            },
            BcfMarkupPhase::Prefix { priority, .. } if priority.is_some() => {
                OriginalBcfTextField::close_slot(priority, graph, read, cx)?;
                return Ok(false);
            },${retireLeaf}
            _ => {},
        }
        if !cx.charge_retirement_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(false); }
        *slot = None;
        Ok(true)
    }
}

`;
const test=`        use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::OriginalBcfMarkup;
        let revision = operation.canonical_base_revision;
        assert!(caller.turn(denied, |cx| Ok(OriginalBcfMarkup::new(&graph, read, revision, 0, cx))).unwrap().unwrap().is_none());
        let mut markup = caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfMarkup::new(&graph, read, revision, 0, cx))).unwrap().unwrap();
        assert!(caller.turn(CLOSE_GRANT, |cx| Ok(markup.as_mut().unwrap().prepare(&twin, read, cx))).unwrap().is_err());
        assert!(caller.turn(CLOSE_GRANT, |cx| Ok(markup.as_mut().unwrap().prepare(&graph, other, cx))).unwrap().is_err());
        let mut markup_bytes = Vec::new();
        for _ in 0..50_000 {
            let driver = markup.as_mut().unwrap();
            if driver.complete() { break; }
            if driver.needs_retirement() {
                caller.retirement_turn(CLOSE_GRANT, |cx| Ok(driver.retire_comment(&graph, read, cx))).unwrap().unwrap();
                continue;
            }
            if let Some(byte) = caller.turn(CLOSE_GRANT, |cx| Ok(driver.prepare(&graph, read, cx))).unwrap().unwrap() {
                if markup_bytes.is_empty() {
                    assert!(!caller.turn(CLOSE_GRANT, |cx| {
                        cx.consume_fuel(cx.fuel_remaining());
                        Ok(driver.commit(&graph, read, cx))
                    }).unwrap().unwrap());
                    assert_eq!(caller.turn(CLOSE_GRANT, |cx| Ok(driver.prepare(&graph, read, cx))).unwrap().unwrap(), Some(byte));
                }
                assert!(caller.turn(CLOSE_GRANT, |cx| Ok(driver.commit(&graph, read, cx))).unwrap().unwrap());
                markup_bytes.push(byte);
            }
        }
        assert!(markup.as_ref().unwrap().complete());
        let archive = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::export_bcf(&snapshot).unwrap();
        let package = semio_framework_deflate::zip_archive::ZipArchive::parse(&archive).unwrap();
        assert_eq!(markup_bytes, package.read("66900fc5-ba9a-5f3b-9267-e0eea9b353e3/markup.bcf", 1 << 20).unwrap());
        if !no_optionals {
            assert!(caller.turn(denied, |cx| Ok(markup.as_mut().unwrap().receive_viewpoint(&graph, read, cx))).unwrap().unwrap().is_none());
            let mut opening = caller.turn(CLOSE_GRANT, |cx| Ok(markup.as_mut().unwrap().receive_viewpoint(&graph, read, cx))).unwrap().unwrap();
            assert!(opening.is_some());
            for _ in 0..1024 {
                if opening.is_none() { break; }
                caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfViewpointOpening::close_slot(&mut opening, &graph, read, cx))).unwrap().unwrap();
            }
            assert!(opening.is_none());
        }
        for _ in 0..1024 {
            if markup.is_none() { break; }
            caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfMarkup::close_slot(&mut markup, &graph, read, cx))).unwrap().unwrap();
        }
        assert!(markup.is_none());
`;
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"eebdce1c29d59b924c8f1ed335d59241aea37d68149dd2b1cbb6b4ee0835cfed").toString());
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
    const i=body.indexOf("async fn issued_bcf_house_fields_preserve_source_and_transaction()");
    const marker="        let mut header = caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfHeader::new";
    const at=body.indexOf(marker,i);
    if(i<0||at<=i||body.indexOf(marker,at+marker.length)>=0)throw Error("Integration test anchor changed");
    body=body.slice(0,at)+test+body.slice(at);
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
