import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"pm"), out=join(gen,"pr");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("pm changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const pm=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(pm.get(r.path)!)!==r.post)throw Error("pm postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",file=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(pm.get(file)!).toString("utf8");
a=once(a,"use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};","use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};\nuse semio_os_kernel::os_store::snapshot_read::SnapshotRead;");
a=once(a,"    writer: Option<ControlledRetirement<StagedExport>>,\n    complete: bool,","    writer: Option<ControlledRetirement<StagedExport>>,\n    snapshot_read: Option<ControlledRetirement<SnapshotRead<ModelSnapshot>>>,\n    complete: bool,");
a=once(a,"cold_column_refusal: None, writer: None, complete: false","cold_column_refusal: None, writer: None, snapshot_read: None, complete: false");
a=once(a,"        self.writer.as_ref().map_or_else(|| self.original_storeys.retirement_demands(bytes), |writer| writer.selected_demand(bytes))",`        if let Some(writer) = self.writer.as_ref() { return writer.selected_demand(bytes); }
        if !self.original_storeys.terminal_is_empty() { return self.original_storeys.retirement_demands(bytes); }
        self.snapshot_read.as_ref().map_or(Ok(Default::default()), |read| read.selected_demand(bytes))`);
const close=`        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        let done = self.original_storeys.close_step(cx).map_err(original_failure)?;
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        Ok(if done { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })`;
const closeNext=`        if !self.original_storeys.terminal_is_empty() {
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            let done = self.original_storeys.close_step(cx).map_err(original_failure)?;
            let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
            return Ok(if done && self.snapshot_read.is_none() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } });
        }
        let Some(read) = self.snapshot_read.as_mut() else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        let bytes = cx.retained_grant().maximum_copy_bytes;
        let demand = read.selected_demand(bytes)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| read.step(bytes, effect))?;
        if read.terminal_is_empty() { self.snapshot_read = None; }
        Ok(step)`;
a=once(a,close,closeNext);
a=once(a,"self.writer.is_none() && self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty()","self.writer.is_none() && self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty() && self.snapshot_read.is_none()");
const anchor="        let snapshot = input.snapshot;\n";
const insert=`        if self.snapshot_read.is_some() && format != "bcf" {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original BCF export format changed while holding its source").into());
        }
        if format == "bcf" {
            if self.snapshot_read.is_none() {
                let Some(read) = input.snapshot_read.take_current(input.operation.generation, input.operation.canonical_base_revision, cx)? else {
                    return Ok(ArtifactCommandWorkStep::Pending { stage: "bim-export-source", preview: INFER_PREVIEW });
                };
                self.snapshot_read = Some(ControlledRetirement::retain(read));
                return Ok(ArtifactCommandWorkStep::Progress { stage: "bim-export-source", preview: INFER_PREVIEW });
            }
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original())
                .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original BCF snapshot read is retiring"))?;
            if !input.snapshot_read.source.is_some_and(|source| source.matches(cx))
                || !read.commit_authority_matches(input.operation.generation, input.operation.canonical_base_revision)
                || !std::ptr::eq(read.get(), input.snapshot) {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original BCF export snapshot or authority changed").into());
            }
        }
`;
a=once(a,anchor,insert+anchor);
let b=Buffer.from(pm.get(test)!).toString("utf8");
const newtest=`
#[semio_framework_async_macros::async_test]
async fn mounted_bcf_refuses_missing_original_snapshot_read() {
    use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::ModelExportWork;

    let snapshot = demo();
    let owner = empty_instance();
    let history = HistoryView::empty();
    let operation = AppOperationContext {
        app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id: 1,
        generation: 1, canonical_base_revision: [7; 32], retained: CLOSE_STOCK, authoring_seed: String::new(),
    };
    let command = BimCommand::ExportModel(ExportModel { format: "bcf".into(), pressed: None });
    let config = NoConfig::default();
    let interaction = protocol::InteractionState::default();
    let hover = Default::default();
    let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
        command: &command, snapshot: &snapshot, snapshot_owner: None,
        snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation),
        config: &config, history: &history, interaction: &interaction, hover: &hover,
        context: None, operation: &operation,
    };
    let mut work = ModelExportWork::new("exportModel", owner.clone());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
    let result = caller.turn(CLOSE_GRANT, |cx| Ok(work.step(&input, cx))).expect("original caller");
    assert!(result.is_err(), "BCF must not emit from an unissued snapshot");
    assert!(work.terminal_is_empty());
    close_projection(&owner, &mut caller);
    caller.retire(CLOSE_STOCK);
}
`;
const marker="fn finished(job: &mut ExportJob, snapshot: &ModelSnapshot) -> (Output, Vec<&'static str>) {";
b=once(b,marker,newtest+"\n"+marker);
const modified=new Map([[file,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result);
const files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
