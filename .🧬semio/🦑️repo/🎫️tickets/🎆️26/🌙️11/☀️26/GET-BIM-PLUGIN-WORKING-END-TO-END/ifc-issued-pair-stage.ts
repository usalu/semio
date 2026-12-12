import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"rt"), out=join(gen,"rv"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("rt changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("rt postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,160));return s.replace(a,b)};
let a=Buffer.from(images.get(ifc)!).toString("utf8"),b=Buffer.from(images.get(editor)!).toString("utf8");
a=once(a,'    notes: Vec<String>,\n}\n\nimpl IfcExportArtifact {','    notes: Vec<String>,\n    source: Option<(usize, u16, u64, usize)>,\n}\n\nimpl IfcExportArtifact {');
a=once(a,'    pub fn export_bcf(&self, model: &ModelSnapshot) -> Result<Vec<u8>, String> {','    fn export_bcf(&self, model: &ModelSnapshot) -> Result<Vec<u8>, String> {');
a=once(a,'    fn resolver(&self) -> Result<impl Fn(&str) -> Option<String>, String> {',`    /// 💬️ Maps issues only from the same live issued read that produced this artifact.
    pub fn export_bcf_issued(&self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>) -> Result<Vec<u8>, String> {
        let binding = source_binding(read)?;
        if self.source != Some(binding) { return Err("IFC artifact source changed".into()); }
        self.export_bcf(read.try_get().ok_or_else(|| "IFC source read is empty".to_string())?)
    }

    fn resolver(&self) -> Result<impl Fn(&str) -> Option<String>, String> {`);
a=once(a,'    let bcf = ifc.export_bcf(model)?;\n    Ok(IfcBcfPair { ifc, bcf })', '    let bcf = ifc.export_bcf(model)?;\n    Ok(IfcBcfPair { ifc, bcf })');
a=once(a,'/// 🔗️ Holds one immutable model borrow and its own checked inference through IFC emission and BCF mapping.',`/// 🔗️ Builds an IFC and BCF together from one immutable snapshot and inference borrow.
pub fn inferred_to_paired_artifacts(schema: Schema, model: &ModelSnapshot, inferred: &ModelInference) -> Result<IfcBcfPair, String> {
    let ifc = inferred_to_artifact(schema, model, inferred)?;
    let bcf = ifc.export_bcf(model)?;
    Ok(IfcBcfPair { ifc, bcf })
}

/// 🔗️ Holds one immutable model borrow and its own checked inference through IFC emission and BCF mapping.`);
a=once(a,'Ok(IfcExportArtifact { bytes: encode(schema, document)?, authored_guids, notes })','Ok(IfcExportArtifact { bytes: encode(schema, document)?, authored_guids, notes, source: None })');
a=once(a,'    split_walls: bool,\n    cold_structure:', '    split_walls: bool,\n    source: Option<(usize, u16, u64, usize)>,\n    cold_structure:');
a=once(a,'split_walls: false, cold_structure: Default::default()', 'split_walls: false, source: None, cold_structure: Default::default()');
a=once(a,'impl StagedExport {',`fn source_binding(read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>) -> Result<(usize, u16, u64, usize), String> {
    let (registry, index, generation) = read.lease_identity().ok_or_else(|| "IFC source lease is empty".to_string())?;
    let model = read.try_get().ok_or_else(|| "IFC source read is empty".to_string())?;
    Ok((registry, index, generation, model as *const ModelSnapshot as usize))
}

impl StagedExport {`);
a=once(a,'    /// 📈️ How far the stages are, from zero to one.',`    /// 🎟️ Starts a writer bound to one live issued snapshot read.
    pub fn new_issued(schema: Schema, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>) -> Result<Self, String> {
        let source = source_binding(read)?;
        let model = read.try_get().ok_or_else(|| "IFC source read is empty".to_string())?;
        let mut writer = Self::new(schema, model);
        writer.source = Some(source);
        Ok(writer)
    }

    fn issued_model<'a>(&self, read: &'a semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>) -> Result<&'a ModelSnapshot, String> {
        if self.source.is_none() || self.source != Some(source_binding(read)?) { return Err("IFC writer source changed".into()); }
        read.try_get().ok_or_else(|| "IFC source read is empty".to_string())
    }

    fn stamp(&self, result: Result<IfcExportArtifact, String>) -> Result<IfcExportArtifact, String> {
        result.map(|mut artifact| { artifact.source = self.source; artifact })
    }

    /// 🎟️ Advances one ordinary stage against the exact issued read.
    pub fn step_issued(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, inferred: &ModelInference) -> Option<Result<IfcExportArtifact, String>> {
        let model = match self.issued_model(read) { Ok(model) => model, Err(error) => return Some(Err(error)) };
        let result = self.step_with_levels(model, inferred, None)?;
        Some(self.stamp(result))
    }

    /// 🎟️ Advances one original-level stage against the exact issued read.
    pub fn step_from_levels_issued(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, level_of: impl Fn(&str) -> Option<StoreyLevel>) -> Option<Result<IfcExportArtifact, String>> {
        let model = match self.issued_model(read) { Ok(model) => model, Err(error) => return Some(Err(error)) };
        let result = self.step_with_levels(model, &ModelInference::default(), Some(&level_of))?;
        Some(self.stamp(result))
    }

    /// 🎟️ Advances one wall against the exact issued read.
    pub fn step_wall_issued(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, inferred: &ModelInference) -> Result<Option<(usize, Option<u64>)>, String> {
        let model = self.issued_model(read)?;
        self.step_wall_inner(model, inferred)
    }

    /// 🎟️ Advances one opening against the exact issued read.
    pub fn step_opening_issued(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, inferred: &ModelInference, placement: Option<u64>) -> Result<bool, String> {
        let model = self.issued_model(read)?;
        self.step_opening_inner(model, inferred, placement)
    }

    /// 📈️ How far the stages are, from zero to one.`);
a=once(a,'        self.step_with_levels(model, inferred, None)\n    }','        if self.source.is_some() { return Some(Err("issued IFC writer requires its source read".into())); }\n        self.step_with_levels(model, inferred, None)\n    }');
a=once(a,'    pub fn step_wall(&mut self, model: &ModelSnapshot, inferred: &ModelInference) -> Result<Option<(usize, Option<u64>)>, String> {',`    pub fn step_wall(&mut self, model: &ModelSnapshot, inferred: &ModelInference) -> Result<Option<(usize, Option<u64>)>, String> {
        if self.source.is_some() { return Err("issued IFC writer requires its source read".into()); }
        self.step_wall_inner(model, inferred)
    }

    fn step_wall_inner(&mut self, model: &ModelSnapshot, inferred: &ModelInference) -> Result<Option<(usize, Option<u64>)>, String> {`);
a=once(a,'    pub fn step_opening(&mut self, model: &ModelSnapshot, inferred: &ModelInference, placement: Option<u64>) -> Result<bool, String> {',`    pub fn step_opening(&mut self, model: &ModelSnapshot, inferred: &ModelInference, placement: Option<u64>) -> Result<bool, String> {
        if self.source.is_some() { return Err("issued IFC writer requires its source read".into()); }
        self.step_opening_inner(model, inferred, placement)
    }

    fn step_opening_inner(&mut self, model: &ModelSnapshot, inferred: &ModelInference, placement: Option<u64>) -> Result<bool, String> {`);
a=once(a,'        self.step_with_levels(model, &ModelInference::default(), Some(&level_of))\n    }', '        if self.source.is_some() { return Some(Err("issued IFC writer requires its source read".into())); }\n        self.step_with_levels(model, &ModelInference::default(), Some(&level_of))\n    }');
b=once(b,'fn issues_output(model: &ModelSnapshot, artifact: &IfcExportArtifact) -> Result<Output, Fault> {\n    let bytes = artifact.export_bcf(model).map_err(|error| failed("bcf", error))?;', 'fn issues_output(model: &ModelSnapshot, bytes: Vec<u8>) -> Result<Output, Fault> {');
b=once(b,'        "bcf" | "ifc2x3" | "ifc4" => {',`        "bcf" => {
            let pair = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::inferred_to_paired_artifacts(Schema::Ifc4, model, inferred).map_err(|error| failed("bcf", error))?;
            return issues_output(model, pair.into_parts().1);
        }
        "ifc2x3" | "ifc4" => {`);
b=once(b,'    if format == "bcf" { return issues_output(model, &artifact); }\n    artifact_output(&stem(&model.project.name), artifact)', '    if format == "bcf" { return Err(failed("bcf", "BCF requires a source-bound pair")); }\n    artifact_output(&stem(&model.project.name), artifact)');
b=once(b,'    writer: Option<StagedExport>,\n}', '    writer: Option<StagedExport>,\n    complete: bool,\n}');
b=once(b,'Self { format,analysis:Analysis::new(instance),writer:None }','Self { format,analysis:Analysis::new(instance),writer:None,complete:false }');
b=once(b,'        match (&self.writer, schema_of(&self.format)) {','        if self.complete { return 1.0; }\n        match (&self.writer, schema_of(&self.format)) {');
b=once(b,'        let Some(schema) = schema_of(&self.format) else {\n            return self.analysis.read_cold(snapshot, |inferred| encode(&self.format, snapshot, inferred)).map_err(ended)?.map(Advance::Done);\n        };',`        if self.format == "bcf" {
            let output = self.analysis.read_cold(snapshot, |inferred| encode(&self.format, snapshot, inferred)).map_err(ended)??;
            self.complete = true;
            return Ok(Advance::Done(output));
        }
        let Some(schema) = schema_of(&self.format) else {
            return self.analysis.read_cold(snapshot, |inferred| encode(&self.format, snapshot, inferred)).map_err(ended)?.map(Advance::Done);
        };`);
b=once(b,'        let writer = self.writer.get_or_insert_with(|| ControlledRetirement::retain(StagedExport::new(schema, snapshot)));',`        if self.writer.is_none() {
            self.writer = Some(ControlledRetirement::retain(StagedExport::new_issued(schema, read).map_err(|error| failed(format, error))?));
        }
        let writer = self.writer.as_mut().expect("issued IFC writer");`);
b=once(b,'writer.step_from_levels(snapshot, |id| self.original_storeys.get(read, id))','writer.step_from_levels_issued(read, |id| self.original_storeys.get(read, id))');
b=once(b,'let output = if format == "bcf" { issues_output(snapshot, artifact)? } else', 'let output = if format == "bcf" { issues_output(snapshot, artifact.export_bcf_issued(read).map_err(|error| failed("bcf", error))?)? } else');
b=once(b,'        let writer = &mut self.writer;\n        let artifact = &mut self.artifact;',`        let issued_read = self.snapshot_read.as_ref().and_then(|owner| owner.original());
        let writer = &mut self.writer;
        let artifact = &mut self.artifact;`);
b=once(b,'            let writer = writer.get_or_insert_with(|| ControlledRetirement::retain(StagedExport::new(schema, snapshot)));',`            let read = issued_read.ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC snapshot read is retiring"))?;
            if writer.is_none() {
                *writer = Some(ControlledRetirement::retain(StagedExport::new_issued(schema, read).map_err(|error| failed(format, error))?));
            }
            let writer = writer.as_mut().expect("issued IFC writer");`);
b=once(b,'writer.step_wall(snapshot, inferred)','writer.step_wall_issued(read, inferred)');
b=once(b,'writer.step_opening(snapshot, inferred, *wall_host)','writer.step_opening_issued(read, inferred, *wall_host)');
b=once(b,'            match writer.step(snapshot, inferred) {','            match writer.step_issued(read, inferred) {');
b=once(b,'if format == "bcf" { issues_output(snapshot, completed).map(Some).map_err(OriginalTurnFailure::from) }','if format == "bcf" { completed.export_bcf_issued(read).map_err(|error| OriginalTurnFailure::from(failed("bcf", error))).and_then(|bytes| issues_output(snapshot, bytes).map(Some).map_err(OriginalTurnFailure::from)) }');
const modified=new Map([[ifc,a],[editor,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
