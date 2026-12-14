import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"), stage="hosted-ifc-bootstrap-custody-delta";
const old="81cbf1afea81872ea9f8f23d2ca816c7917f804fbd45fa4985794c32fc693e0c";
const live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";
const hash=b=>createHash("sha256").update(b).digest("hex");
if(hash(await readFile(path))!==live)throw Error("live editor preimage changed");
let s=await readFile(join(g,"house-bcf-all-openings-64-roof-space-scoped-product-fixture","objects",old),"utf8");
if(hash(s)!==old)throw Error("canonical editor object changed");
function replace(a,b){if(s.split(a).length!==2)throw Error("anchor missing or duplicated: "+a.slice(0,90));s=s.replace(a,b)}
replace("    writer: Option<ControlledRetirement<StagedExport>>,\n    artifact:", "    writer: Option<ControlledRetirement<StagedExport>>,\n    original_bootstrap: Option<semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::OriginalIfcColdBootstrap>,\n    artifact:");
replace("writer: None, artifact: None, snapshot_read:", "writer: None, original_bootstrap: None, artifact: None, snapshot_read:");
replace("    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {\n        if let Some(writer)", "    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {\n        if let Some(bootstrap) = self.original_bootstrap.as_ref() { return bootstrap.close_demand(bytes); }\n        if let Some(writer)");
replace("        let Some(writer) = self.writer.as_mut() else { return close_export_writer!(@next self, cx, $close); };", `        if self.original_bootstrap.is_some() {
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("original IFC bootstrap read is retiring"))?;
            let before = cx.retained_progress(); let reserved = cx.reserved_return_progress(); let fuel = cx.fuel_remaining();
            semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::OriginalIfcColdBootstrap::close_slot(&mut self.original_bootstrap, read, cx).map_err(original_failure)?;
            let progress = cx.fresh_retained_progress_since(before, reserved)?;
            return Ok(if fuel == cx.fuel_remaining() && progress == Default::default() { InteractiveJobCloseStep::Blocked } else { InteractiveJobCloseStep::Pending { progress } });
        }
        let Some(writer) = self.writer.as_mut() else { return close_export_writer!(@next self, cx, $close); };`);
replace("        self.writer.is_none() && self.artifact.is_none()", "        self.original_bootstrap.is_none() && self.writer.is_none() && self.artifact.is_none()");
replace("    fn step_original_ifc(\n", `    fn advance_original_ifc4_bootstrap(&mut self, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::OriginalIfcColdBootstrap;
        if self.writer.is_some() { return Err(ValueError::invariant("IFC bootstrap already has a writer").into()); }
        let read = self.snapshot_read.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("original IFC bootstrap read is retiring"))?;
        if self.original_bootstrap.is_none() {
            self.original_bootstrap = OriginalIfcColdBootstrap::new(read, revision, Schema::Ifc4, cx).map_err(original_failure)?;
            return Ok(false);
        }
        if let Some(writer) = self.original_bootstrap.as_mut().expect("IFC bootstrap admitted").step(read, cx).map_err(original_failure)? {
            self.writer = Some(ControlledRetirement::retain(writer));
            return Ok(true);
        }
        Ok(false)
    }

    fn step_original_ifc(
`);
const dir=join(g,stage), next=hash(s);await mkdir(join(dir,"objects"),{recursive:true});await writeFile(join(dir,"objects",next),s);
const updates=JSON.stringify([[path,live,old,next]]);await writeFile(join(dir,"updates.json"),updates);
console.log(JSON.stringify({stage,object:next,manifest:hash(updates),live,old}));
