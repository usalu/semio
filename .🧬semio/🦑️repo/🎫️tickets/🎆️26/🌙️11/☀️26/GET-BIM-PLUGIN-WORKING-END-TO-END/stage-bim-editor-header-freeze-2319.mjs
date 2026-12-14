import assert from "node:assert/strict";
import { mkdirSync as mkdir, readFileSync as read, writeFileSync as write } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2315");
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inv=read(join(stage,"inventory.json"));assert.equal(hash(inv),"c56fc7dadfed1cff648d43357185d18059fcef0efa3fa2d72703eb8b0f64d087");
const [path,live,pre]=JSON.parse(inv).find(([p])=>p.endsWith("📤️export-model/🦀️.rs"));
let source=read(join(stage,"objects",pre),"utf8");assert.equal(hash(source),pre);
function change(a,b){assert.equal(source.split(a).length,2,a);source=source.replace(a,b);}
change("OriginalIfc4Freeze, OriginalIfcWallConnectionRun,","OriginalIfc4Freeze, OriginalIfcHeader, OriginalIfcWallConnectionRun,");
const field="    ifc4_wall_connections: ControlledRetirement<OriginalIfcWallConnectionRun>,";
change(field,field+"\n    ifc4_header: Option<OriginalIfcHeader>,\n    ifc4_freeze: ControlledRetirement<OriginalIfc4Freeze>,");
const init="ifc4_wall_connections: ControlledRetirement::empty(),";
change(init,init+" ifc4_header: None, ifc4_freeze: ControlledRetirement::empty(),");
const terminal="        self.writer.is_none() && self.ifc4_classification_groups.terminal_is_empty()";
change(terminal,"        self.writer.is_none() && self.ifc4_freeze.terminal_is_empty() && self.ifc4_header.is_none() && self.ifc4_wall_connections.terminal_is_empty() && self.ifc4_classification_groups.terminal_is_empty()");
const close="        if let Some(owner) = self.ifc4_bcf_targets_run.as_ref() { return owner.close_demand(bytes); }";
change(close,close+"\n        if !self.ifc4_freeze.terminal_is_empty() { return self.ifc4_freeze.selected_demand(bytes); }\n        if let Some(owner) = self.ifc4_header.as_ref() { return owner.close_demand(bytes); }");
const retire="        if !self.ifc4_wall_connections.terminal_is_empty() {\n";
change(retire,`        if !self.ifc4_freeze.terminal_is_empty() {
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = self.ifc4_freeze.selected_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| self.ifc4_freeze.step(bytes, effect))?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, other => other });
        }
        if self.ifc4_header.is_some() {
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("issued IFC header snapshot retiring"))?;
            let step = OriginalIfcHeader::close_slot(&mut self.ifc4_header, read, cx)?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, other => other });
        }
`+retire);
const marker="    /// ➡ Builds the issued wall/stair identities and one authored BCF issue using retained editor sources.";
change(marker,`    /// 🧊 Retains the authorized header and freezes the completed source-bound IFC4 graph.
    fn advance_issued_ifc4_freeze_step(&mut self, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.complete || self.ifc_graph.is_some() || !matches!(self.snapshot_format.and_then(schema_of), Some(Schema::Ifc4)) {
            return Err(ValueError::invariant("issued IFC freeze outside editor export").into());
        }
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("issued IFC freeze snapshot retiring"))?;
        if !read.commit_authority_matches(cx.generation().0, revision) { return Err(ValueError::invariant("issued IFC freeze revision changed").into()); }
        let classifications = self.ifc4_classification_completion.original().ok_or_else(|| ValueError::invariant("issued IFC freeze classifications missing"))?;
        let walls = self.ifc4_wall_connections.original().ok_or_else(|| ValueError::invariant("issued IFC freeze wall connections missing"))?;
        let slot = self.ifc4_freeze.original_slot_mut().ok_or_else(|| ValueError::invariant("issued IFC freeze retiring"))?;
        if self.ifc4_header.is_none() {
            if slot.is_some() { return Err(ValueError::invariant("issued IFC freeze header owner missing").into()); }
            self.ifc4_header = OriginalIfcHeader::new(read, revision, Schema::Ifc4, cx)?;
            return Ok(false);
        }
        let header = self.ifc4_header.as_mut().expect("admitted IFC header");
        if slot.is_none() && !header.step(read, cx)? { return Ok(false); }
        let staged = self.writer.as_mut().and_then(|owner| owner.original_mut()).ok_or_else(|| ValueError::invariant("issued IFC freeze writer missing"))?;
        staged.freeze_original_ifc4_graph_step(read, walls.source(), classifications, header, slot, cx).map_err(original_failure)
    }

    /// 📥 Hands the frozen IFC4 document to the normal segmented download receiver.
    pub fn advance_issued_ifc4_document_step(&mut self, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.snapshot_format != Some("ifc4") || self.complete || self.ifc_transferred || self.ifc_pages.is_some() || self.bcf_document.is_some() {
            return Err(ValueError::invariant("issued IFC4 document outside its editor receiver").into());
        }
        if !self.advance_issued_ifc4_freeze_step(revision, cx)? { return Ok(false); }
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("issued IFC4 document snapshot retiring"))?;
        let freeze = self.ifc4_freeze.original_mut().ok_or_else(|| ValueError::invariant("issued IFC4 graph freeze missing"))?;
        freeze.transfer_issued_document_step(&mut self.ifc_graph, read, revision, cx)
    }

`+marker);
const post=hash(source),out=join(g,"bim-editor-header-freeze-2319-delta");
const rustfmt=Bun.spawnSync(["rustup","which","rustfmt"]).stdout.toString().trim();
const parsed=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"inherit"});assert.equal(parsed.exitCode,0);
mkdir(join(out,"objects"),{recursive:true});write(join(out,"objects",post),source);
const delta=JSON.stringify([[path,live,pre,post]]);write(join(out,"updates.json"),delta);console.log(JSON.stringify({manifest:hash(delta),post,pre}));
