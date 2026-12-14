import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),source=join(generated,"zee-house-bcf-archive-queue"),target=join(generated,"house-bcf-document-archive-retirement");
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
const rust=`
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{
    OriginalBcfMarkup, OriginalBcfPagedMarkup, OriginalBcfPagedVersion, OriginalBcfPagedViewpoint,
    OriginalBcfVersion, OriginalBcfViewpoint, OriginalBcfViewpointOpening, OriginalBcfZipName,
};
use semio_framework_value::SharedUtf8;

const BCF_ZIP_LIMIT: usize = u16::MAX as usize - 1;

enum BcfDocumentPhase {
    Version(Option<OriginalBcfVersion>, Option<OriginalBcfPagedVersion>),
    Markup(Option<OriginalBcfMarkup>, Option<OriginalBcfPagedMarkup>),
    Viewpoint(Option<OriginalBcfViewpointOpening>, Option<OriginalBcfViewpoint>, Option<OriginalBcfPagedViewpoint>),
    Finish,
}

/// 🗂️ Produces the source-ordered version and topic members in one real segmented BCF archive.
pub struct OriginalBcfDocumentArchive {
    source: Source,
    archive: Option<OriginalBcfArchive<BCF_ZIP_LIMIT>>,
    phase: BcfDocumentPhase,
    ordinal: usize,
    has_viewpoint: bool,
    queue_received: bool,
    naming: Option<OriginalBcfZipName>,
    name: Option<std::sync::Arc<String>>,
    retire_name: Option<ControlledRetirement<SharedUtf8>>,
    record: Option<BcfCentral>,
    entry: Option<BcfEntry>,
    opening: Option<OriginalBcfViewpointOpening>,
    in_archive: bool,
    member_returned: bool,
    finishing: bool,
    sealed: bool,
    closing: bool,
}

impl OriginalBcfDocumentArchive {
    pub fn new(read: &SnapshotRead<ModelSnapshot>, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let source = source(read, revision, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF document cancelled").into()); }
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self {
            source, archive: None, phase: BcfDocumentPhase::Version(None, None), ordinal: 0,
            has_viewpoint: false, queue_received: false, naming: None, name: None, retire_name: None,
            record: None, entry: None, opening: None, in_archive: false, member_returned: false,
            finishing: false, sealed: false, closing: false,
        }))
    }

    fn check(&self, read: &SnapshotRead<ModelSnapshot>, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if source(read, self.source.revision, cx)? != self.source {
            return Err(ValueError::invariant("BCF document source changed"));
        }
        Ok(())
    }

    pub fn receive_queue(&mut self, queue: &mut Option<ArtifactOutputChunks>, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(read, cx)?;
        if self.closing || self.queue_received { return Err(ValueError::invariant("BCF document queue already received").into()); }
        let Some(archive) = self.archive.as_mut() else {
            self.archive = OriginalBcfArchive::new(read, self.source.revision, cx)?;
            return Ok(false);
        };
        self.queue_received = archive.receive_queue(queue, read, cx)?;
        Ok(self.queue_received)
    }

    pub fn needs_retirement(&self) -> bool {
        if self.member_returned && (self.name.is_some() || self.retire_name.is_some()) { return true; }
        if self.naming.is_some() && self.name.is_some() { return true; }
        if self.member_returned && self.entry.is_some() {
            return !matches!(&self.phase, BcfDocumentPhase::Markup(..)) || !self.has_viewpoint || self.opening.is_some();
        }
        match &self.phase {
            BcfDocumentPhase::Markup(_, Some(pages)) => pages.needs_retirement(),
            BcfDocumentPhase::Viewpoint(_, _, Some(pages)) => pages.needs_retirement(),
            _ => false,
        }
    }

    pub fn retire_completed(&mut self, graph: &IfcExportDocument, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.check(read, cx)?;
        if self.member_returned && (self.name.is_some() || self.retire_name.is_some()) {
            self.retire_returned_name(cx)?;
        } else if self.naming.is_some() && self.name.is_some() {
            OriginalBcfZipName::close_slot(&mut self.naming, graph, read, cx)?;
        } else if self.member_returned && self.entry.is_some() && self.needs_retirement() {
            BcfEntry::close_slot(&mut self.entry, &mut self.name, graph, read, cx)?;
        } else {
            match &mut self.phase {
                BcfDocumentPhase::Markup(_, Some(pages)) if pages.needs_retirement() => { pages.retire_comment(graph, read, cx)?; },
                BcfDocumentPhase::Viewpoint(_, _, Some(pages)) if pages.needs_retirement() => { pages.retire_lookup(graph, read, cx)?; },
                _ => return Err(ValueError::invariant("BCF document has no completed owner to retire").into()),
            }
        }
        Ok(())
    }

    fn retire_returned_name(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(retirement) = self.retire_name.as_mut() {
            if !retirement.terminal_is_empty() {
                let demand = retirement.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(effect.grant().maximum_copy_bytes, effect))?;
            } else if cx.charge_retirement_retained_item(size_of::<Option<ControlledRetirement<SharedUtf8>>>(), 0, 0)? {
                self.retire_name = None;
            }
        } else if self.name.is_some() && cx.charge_retirement_retained_item(size_of::<Option<std::sync::Arc<String>>>() + size_of::<Option<ControlledRetirement<SharedUtf8>>>(), 0, 0)? {
            let name = self.name.take().expect("checked returned BCF name");
            self.retire_name = Some(ControlledRetirement::retain(SharedUtf8::from_funded_arc(name)));
        }
        Ok(())
    }

    fn next_topic(&mut self, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let markup_finished = matches!(&self.phase, BcfDocumentPhase::Markup(..));
        if markup_finished && self.has_viewpoint {
            if self.opening.is_none() { return Err(ValueError::invariant("BCF document viewpoint handoff missing").into()); }
            if !cx.charge_retained_item(size_of::<Option<OriginalBcfViewpointOpening>>(), 0, 0)? { return Ok(()); }
            self.phase = BcfDocumentPhase::Viewpoint(self.opening.take(), None, None);
            self.member_returned = false;
            return Ok(());
        }
        let ordinal = if matches!(&self.phase, BcfDocumentPhase::Version(..)) { 0 } else {
            self.ordinal.checked_add(1).ok_or_else(|| ValueError::invariant("BCF document topic index overflow"))?
        };
        let model = read.try_get().ok_or_else(|| ValueError::invariant("BCF document source retired"))?;
        let topic = model.issues.get_index(ordinal);
        let has_viewpoint = topic.is_some_and(|(_, issue)| issue.viewpoint.is_some() || !issue.elements.is_empty());
        if !cx.charge_work_unit() { return Ok(()); }
        self.ordinal = ordinal;
        self.has_viewpoint = has_viewpoint;
        self.phase = if topic.is_some() { BcfDocumentPhase::Markup(None, None) } else { BcfDocumentPhase::Finish };
        self.member_returned = false;
        Ok(())
    }

    pub fn advance(&mut self, graph: &IfcExportDocument, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF document cancelled").into()); }
        if self.closing || !self.queue_received { return Err(ValueError::invariant("BCF document cannot advance").into()); }
        if self.sealed { return Ok(true); }
        if self.needs_retirement() { return Ok(false); }
        let archive = self.archive.as_mut().expect("BCF output queue has an owner");
        if matches!(&self.phase, BcfDocumentPhase::Finish) {
            if !self.finishing { self.finishing = archive.finish_entries(read, cx)?; return Ok(false); }
            self.sealed = archive.advance(graph, read, cx)?;
            return Ok(self.sealed);
        }
        if self.in_archive {
            if archive.entry_complete() {
                if archive.take_entry(&mut self.entry, read, cx)? { self.in_archive = false; self.member_returned = true; }
            } else { archive.advance(graph, read, cx)?; }
            return Ok(false);
        }
        if self.member_returned {
            if let Some(entry) = self.entry.as_mut() {
                self.opening = entry.take_viewpoint(graph, read, cx)?;
            } else { self.next_topic(read, cx)?; }
            return Ok(false);
        }
        if self.entry.is_some() {
            self.in_archive = archive.receive_entry(&mut self.entry, graph, read, cx)?;
            return Ok(false);
        }
        if let Some(naming) = self.naming.as_mut() {
            naming.advance(&mut self.name, graph, read, cx)?;
            return Ok(false);
        }
        let rev = self.source.revision;
        if self.name.is_some() {
            let at = archive.offset(read, cx)?;
            match &mut self.phase {
                BcfDocumentPhase::Version(_, pages) if at == 0 => BcfEntry::receive_version(&mut self.entry, pages, &mut self.name, graph, read, cx)?,
                BcfDocumentPhase::Markup(_, pages) => BcfEntry::receive_markup(&mut self.entry, pages, &mut self.name, at, graph, read, cx)?,
                BcfDocumentPhase::Viewpoint(_, _, pages) => BcfEntry::receive_viewpoint(&mut self.entry, pages, &mut self.name, at, graph, read, cx)?,
                _ => return Err(ValueError::invariant("BCF ZIP member order changed").into()),
            };
            return Ok(false);
        }
        match &mut self.phase {
            BcfDocumentPhase::Version(xml, pages) => {
                if let Some(pages) = pages.as_mut() {
                    if pages.complete() { self.naming = OriginalBcfZipName::version(graph, read, rev, cx)?; }
                    else { pages.advance(graph, read, cx)?; }
                } else if xml.is_some() { *pages = OriginalBcfPagedVersion::receive(xml, graph, read, cx)?; }
                else { *xml = OriginalBcfVersion::new(graph, read, rev, cx)?; }
            },
            BcfDocumentPhase::Markup(xml, pages) => {
                if let Some(pages) = pages.as_mut() {
                    if pages.complete() { self.naming = OriginalBcfZipName::markup(pages, graph, read, cx)?; }
                    else { pages.advance(graph, read, cx)?; }
                } else if xml.is_some() { *pages = OriginalBcfPagedMarkup::receive(xml, graph, read, cx)?; }
                else { *xml = OriginalBcfMarkup::new(graph, read, rev, self.ordinal, cx)?; }
            },
            BcfDocumentPhase::Viewpoint(opening, xml, pages) => {
                if let Some(pages) = pages.as_mut() {
                    if pages.complete() { self.naming = OriginalBcfZipName::viewpoint(pages, graph, read, cx)?; }
                    else { pages.advance(graph, read, cx)?; }
                } else if xml.is_some() { *pages = OriginalBcfPagedViewpoint::receive(xml, graph, read, cx)?; }
                else { *xml = OriginalBcfViewpoint::receive(opening, graph, read, cx)?; }
            },
            BcfDocumentPhase::Finish => unreachable!(),
        }
        Ok(false)
    }

    pub fn take(&mut self, out: &mut Option<ArtifactOutputChunks>, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(read, cx)?;
        if !self.sealed || self.closing { return Err(ValueError::invariant("BCF document output unavailable").into()); }
        self.archive.as_mut().ok_or_else(|| ValueError::invariant("BCF document archive missing"))?.take(out, read, cx)
    }

    pub fn close_slot(slot: &mut Option<Self>, graph: &IfcExportDocument, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(owner) = slot.as_mut() else { return Ok(true); };
        owner.check(read, cx)?;
        if !owner.closing {
            if !cx.charge_retirement_retained_item(size_of::<bool>(), 0, 0)? { return Ok(false); }
            owner.closing = true;
            return Ok(false);
        }
        if owner.retire_name.is_some() || owner.name.is_some() {
            owner.retire_returned_name(cx)?;
            return Ok(false);
        }
        if owner.record.is_some() {
            if !cx.charge_retirement_retained_item(size_of::<Option<BcfCentral>>() + size_of::<Option<std::sync::Arc<String>>>(), 0, 0)? { return Ok(false); }
            owner.name = owner.record.take().map(|record| record.name);
            return Ok(false);
        }
        if owner.entry.is_some() { BcfEntry::close_slot(&mut owner.entry, &mut owner.name, graph, read, cx)?; return Ok(false); }
        if owner.archive.is_some() {
            OriginalBcfArchive::close_slot(&mut owner.archive, &mut owner.record, &mut owner.name, graph, read, cx)?;
            return Ok(false);
        }
        if owner.naming.is_some() { OriginalBcfZipName::close_slot(&mut owner.naming, graph, read, cx)?; return Ok(false); }
        if owner.opening.is_some() { OriginalBcfViewpointOpening::close_slot(&mut owner.opening, graph, read, cx)?; return Ok(false); }
        match &mut owner.phase {
            BcfDocumentPhase::Version(_, pages) if pages.is_some() => { OriginalBcfPagedVersion::close_slot(pages, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Version(xml, _) if xml.is_some() => { OriginalBcfVersion::close_slot(xml, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Markup(_, pages) if pages.is_some() => { OriginalBcfPagedMarkup::close_slot(pages, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Markup(xml, _) if xml.is_some() => { OriginalBcfMarkup::close_slot(xml, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Viewpoint(_, _, pages) if pages.is_some() => { OriginalBcfPagedViewpoint::close_slot(pages, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Viewpoint(_, xml, _) if xml.is_some() => { OriginalBcfViewpoint::close_slot(xml, graph, read, cx)?; return Ok(false); },
            BcfDocumentPhase::Viewpoint(opening, _, _) if opening.is_some() => { OriginalBcfViewpointOpening::close_slot(opening, graph, read, cx)?; return Ok(false); },
            _ => {},
        }
        if !cx.charge_retirement_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(false); }
        *slot = None;
        Ok(true)
    }
}
`;
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string|null,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"951b432c16f7f551eb8ef006f7ee7ffa02598834b9ab505571544a5f68c3389c").toString());
const entry=inventory.find(([p])=>p.endsWith("/📤️export-model/🏗️ifc-pages/🦀️.rs"));
if(!entry)throw Error("Expected issued output module");
const [path,live,parent]=entry;
if(live===null){if(existsSync(path))throw Error("Upstream created staged path");}else verified(path,live);
const before=verified(join(source,"tree",path),parent).toString();
if(!before.includes("pub struct OriginalBcfArchive<const N: usize>")||before.includes("pub struct OriginalBcfDocumentArchive"))throw Error("Archive owner scope changed");
const body=before.trimEnd()+"\n\n"+rust.trim()+"\n";
const testRow=inventory.find(([p])=>p.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs"));
if(!testRow||testRow[1]===null)throw Error("Expected guarded BCF regression");
const [testPath,testLive,testParent]=testRow;
verified(testPath,testLive);
const testBefore=verified(join(source,"tree",testPath),testParent).toString();
const testMarker='            assert_eq!(actual, package.read(&name, 1 << 20).unwrap());';
if(testBefore.split(testMarker).length!==2)throw Error("Moved House archive test anchor");
const testBody=testBefore.replace(testMarker,()=>testMarker+"\n"+"\n            if !no_camera && !no_isolation {\n                use super::ifc_pages::OriginalBcfDocumentArchive;\n                use semio_plugin::app::ArtifactOutputChunks;\n                let mut document_caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);\n                let mut queue = None;\n                for _ in 0..128 {\n                    if queue.is_some() { break; }\n                    document_caller.turn(CLOSE_GRANT, |cx| ArtifactOutputChunks::original_birth_admit(4 << 20, &mut queue, cx)).unwrap();\n                }\n                assert!(queue.is_some());\n                let mut document = document_caller.turn(CLOSE_GRANT, |cx| Ok(OriginalBcfDocumentArchive::new(read, operation.canonical_base_revision, cx))).unwrap().unwrap();\n                for _ in 0..128 {\n                    if document_caller.turn(CLOSE_GRANT, |cx| Ok(document.as_mut().unwrap().receive_queue(&mut queue, read, cx))).unwrap().unwrap() { break; }\n                }\n                assert!(queue.is_none());\n                let mut sealed = false;\n                for _ in 0..5_000_000 {\n                    let owner = document.as_mut().unwrap();\n                    if owner.needs_retirement() {\n                        document_caller.retirement_turn(CLOSE_GRANT, |cx| Ok(owner.retire_completed(&graph, read, cx))).unwrap().unwrap();\n                    } else if document_caller.turn(CLOSE_GRANT, |cx| Ok(owner.advance(&graph, read, cx))).unwrap().unwrap() {\n                        sealed = true;\n                        break;\n                    }\n                }\n                assert!(sealed);\n                assert!(document_caller.turn(CLOSE_GRANT, |cx| Ok(document.as_mut().unwrap().take(&mut queue, read, cx))).unwrap().unwrap());\n                let queue = queue.take().unwrap();\n                let mut output = Vec::new();\n                while let Some(chunk) = queue.take_chunk().unwrap() { output.extend_from_slice(&chunk); }\n                assert_eq!(output, archive);\n                for _ in 0..(1 << 18) {\n                    if document.is_none() { break; }\n                    document_caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfDocumentArchive::close_slot(&mut document, &graph, read, cx))).unwrap().unwrap();\n                }\n                assert!(document.is_none());\n                let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(queue);\n                for _ in 0..(1 << 18) {\n                    if retired.terminal_is_empty() { break; }\n                    document_caller.retirement_turn(CLOSE_GRANT, |cx| {\n                        let demand = retired.selected_demand(CLOSE_GRANT.maximum_copy_bytes)?;\n                        semio_framework_job::close_original_effect_step(cx, demand, |effect| retired.step(effect.grant().maximum_copy_bytes, effect))\n                    }).unwrap();\n                }\n                assert!(retired.terminal_is_empty());\n                document_caller.retire(CLOSE_STOCK);\n            }\n");
const pending=mkdtempSync(target+"-");
for(const [p,content] of [[path,body],[testPath,testBody]]){
  const out=join(pending,"tree",p);
  mkdirSync(dirname(out),{recursive:true});writeFileSync(out,content);
}
const manifest=JSON.stringify([[path,live,parent,hash(body)],[testPath,testLive,testParent,hash(testBody)]])+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest)}));
