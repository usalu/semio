import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="qz",outStage="ra"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const commandPath=rows.map(row=>row.path).find(path=>current(path).includes("pub struct ModelExportWork"));
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("async fn mounted_bcf_refuses_missing_original_snapshot_read"));
if(!commandPath||!testPath)throw Error("mounted writer paths changed");
let command=current(commandPath), tests=current(testPath);
command=once(command,"    snapshot_read: Option<ControlledRetirement<SnapshotRead<ModelSnapshot>>>,","    snapshot_read: Option<ControlledRetirement<SnapshotRead<ModelSnapshot>>>,\n    snapshot_format: Option<&'static str>,");
command=once(command,"artifact: None, snapshot_read: None, complete: false","artifact: None, snapshot_read: None, snapshot_format: None, complete: false");
const oldStart=command.indexOf("        let format = payload.format.as_str();",command.indexOf("impl ArtifactCommandWork"));
const oldEnd=command.indexOf("        let mut cold_refusal",oldStart);
if(oldStart<0||oldEnd<=oldStart)throw Error("mounted source transition changed");
command=command.slice(0,oldStart)+`        let format = FORMATS.iter().copied().find(|format| *format == payload.format.as_str()).ok_or_else(|| refusal(&payload.format))?;
        let schema = schema_of(format);
        if self.snapshot_format.is_some_and(|held| held != format) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC export format changed while holding its source").into());
        }
        if schema.is_some() {
            if self.snapshot_read.is_none() {
                let Some(read) = input.snapshot_read.take_current(input.operation.generation, input.operation.canonical_base_revision, cx)? else {
                    return Ok(ArtifactCommandWorkStep::Pending { stage: "bim-export-source", preview: INFER_PREVIEW });
                };
                self.snapshot_read = Some(ControlledRetirement::retain(read));
                self.snapshot_format = Some(format);
                return Ok(ArtifactCommandWorkStep::Progress { stage: "bim-export-source", preview: INFER_PREVIEW });
            }
            let read = self.snapshot_read.as_ref().and_then(|owner| owner.original())
                .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC snapshot read is retiring"))?;
            let issued = read.try_get().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC snapshot read is empty"))?;
            if !input.snapshot_read.source.is_some_and(|source| source.matches(cx))
                || !read.commit_authority_matches(input.operation.generation, input.operation.canonical_base_revision)
                || !std::ptr::eq(issued, input.snapshot) {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original IFC export snapshot or authority changed").into());
            }
        }
        let snapshot = input.snapshot;
`+command.slice(oldEnd);
command=once(command,"if read.terminal_is_empty() { self.snapshot_read = None; }","if read.terminal_is_empty() { self.snapshot_read = None; self.snapshot_format = None; }");
const helper=`type ExportSnapshotRead = semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>;

struct IssuedExportRead {
    registry: semio_os_kernel::os_store::SnapshotReadRegistryHandle,
    slot: std::cell::RefCell<Option<ExportSnapshotRead>>,
    index: u16,
    generation: u64,
}

impl IssuedExportRead {
    fn new(snapshot: &std::sync::Arc<ModelSnapshot>, operation: &semio_plugin::AppOperationContext) -> Self {
        let registry=semio_os_kernel::os_store::SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(operation.generation,operation.canonical_base_revision));
        let lease=registry.try_issue(snapshot.clone()).unwrap_or_else(|_|panic!("export fixture issue failed"));
        let read=ExportSnapshotRead::new(snapshot.clone(),lease);
        let (_,index,generation)=read.lease_identity().expect("export fixture lease");
        Self {registry,slot:std::cell::RefCell::new(Some(read)),index,generation}
    }

    fn view<'a>(&'a self, operation: &'a semio_plugin::AppOperationContext, cx: &semio_framework_job::StepContext<'_>) -> semio_plugin::retained_command::ArtifactCommandSnapshotRead<'a,ModelSnapshot> {
        semio_plugin::retained_command::ArtifactCommandSnapshotRead {original:Some(&self.slot),operation,source:Some(semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx))}
    }

    fn close(self, caller: &mut OriginalJobFixtureCaller) {
        use semio_os_kernel::os_store::snapshot_read::{SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_demands,snapshot_registry_alias_close_step};
        assert!(self.slot.borrow().is_none(),"export work consumed and retired its read");
        if self.registry.contains(self.index,self.generation) {
            caller.turn(CLOSE_STOCK,|cx|{
                drop(self.registry.try_take(self.index,self.generation)?);
                cx.consume_retained(semio_framework_job::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<std::sync::Arc<dyn std::any::Any+Send+Sync>>(),..Default::default()})?;
                cx.consume_fuel(1);
                Ok(())
            }).expect("issuer takes the returned export read");
        }
        assert!(self.registry.terminal_is_empty());
        let mut issuer=Some(SnapshotReadRegistryAliasRetirement::new(self.registry));
        while issuer.is_some(){
            caller.retirement_turn(CLOSE_STOCK,|cx|{
                let demand=snapshot_registry_alias_demands(&issuer)?;
                semio_framework_job::close_original_effect_step(cx,demand,|effect|snapshot_registry_alias_close_step(&mut issuer,effect))
            }).expect("funded export issuer close");
        }
    }
}

`;
const warm=tests.indexOf("async fn the_mounted_work_cancels_and_retires_between_ifc_families");
const cold=tests.indexOf("async fn rectangular_columns_from_a_cold_mounted_operation_match_both_full_ifc_graphs",warm);
const end=tests.indexOf("\n#[",cold);
const testStart=tests.lastIndexOf("#[semio_framework_async_macros::async_test]",warm);
if(testStart<0||warm<0||cold<warm||end<cold)throw Error("mounted tests changed");
let bodies=tests.slice(testStart,end);
const invokes="work.step(&input, cx)";
const issued="work.step(&ArtifactCommandInputs { snapshot_read: issued.view(&operation, cx), ..input }, cx)";
bodies=bodies.replaceAll(invokes,issued);
bodies=once(bodies,"    let snapshot = demo();","    let snapshot = std::sync::Arc::new(demo());");
bodies=once(bodies,"    let render = AppRenderOperationContext {","    let issued = IssuedExportRead::new(&snapshot, &operation);\n    let render = AppRenderOperationContext {");
bodies=once(bodies,'        if stage != "bim-export-infer" {','        if !matches!(stage, "bim-export-infer" | "bim-export-source") {');
const warmClose=bodies.indexOf("    close_projection(&owner, &mut caller);");
if(warmClose<0)throw Error("warm close fixture changed");
bodies=bodies.slice(0,warmClose)+"    issued.close(&mut caller);\n"+bodies.slice(warmClose);
bodies=once(bodies,"    let owner = empty_instance();\n    let empty_projection","    let mut snapshot = std::sync::Arc::new(snapshot);\n    let owner = empty_instance();\n    let empty_projection");
bodies=once(bodies,"        let command = BimCommand::ExportModel(ExportModel { format: format.into(), pressed: None });","        let issued = IssuedExportRead::new(&snapshot, &operation);\n        let command = BimCommand::ExportModel(ExportModel { format: format.into(), pressed: None });");
bodies=once(bodies,'stage: "bim-export-column-plan", .. }));',"stage: \"bim-export-source\", .. }));");
bodies=once(bodies,"let denied = RetainedCloneGrant { maximum_copy_bytes: 1, maximum_capacity_bytes: 0, ..grant };","let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 1, maximum_capacity_bytes: 0, ..grant };");
bodies=once(bodies,"        caller.retire(CLOSE_STOCK);\n    }","        issued.close(&mut caller);\n        caller.retire(CLOSE_STOCK);\n    }");
bodies=once(bodies,'    snapshot.columns.get_mut("col-ground")','    std::sync::Arc::get_mut(&mut snapshot).expect("all export reads have retired").columns.get_mut("col-ground")');
const tilt=bodies.indexOf("    let input = ArtifactCommandInputs",bodies.indexOf("operation_id: 46"));
if(tilt<0)throw Error("cold refusal fixture changed");
bodies=bodies.slice(0,tilt)+"    let issued = IssuedExportRead::new(&snapshot, &operation);\n"+bodies.slice(tilt);
const failed=bodies.lastIndexOf("    assert!(work.terminal_is_empty());");
if(failed<tilt)throw Error("tilt close changed");
bodies=bodies.slice(0,failed)+`    work.begin_close();
    for _ in 0..(1 << 18) {
        if work.terminal_is_empty() { break; }
        caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("refused spatial IFC read retires");
    }
`+bodies.slice(failed);
const last=bodies.lastIndexOf("    caller.retire(CLOSE_STOCK);");
bodies=bodies.slice(0,last)+"    issued.close(&mut caller);\n"+bodies.slice(last);
tests=tests.slice(0,testStart)+helper+bodies+tests.slice(end);
const missingAt=tests.indexOf("async fn mounted_bcf_refuses_missing_original_snapshot_read");
const missingEnd=tests.indexOf("\n#[",missingAt);
let missing=tests.slice(missingAt,missingEnd);
missing=once(missing,"async fn mounted_bcf_refuses_missing_original_snapshot_read", "async fn mounted_ifc_and_bcf_refuse_missing_original_snapshot_read");
missing=once(missing,"    let snapshot = demo();","    for format in [\"ifc2x3\", \"ifc4\", \"bcf\"] {\n    let snapshot = demo();");
missing=once(missing,'format: "bcf".into()', "format: format.into()");
missing=once(missing,'"BCF must not emit from an unissued snapshot"','"IFC-family export must not emit from an unissued snapshot"');
missing=once(missing,"    caller.retire(CLOSE_STOCK);\n}","    caller.retire(CLOSE_STOCK);\n    }\n}");
tests=tests.slice(0,missingAt)+missing+tests.slice(missingEnd);
const changed=new Map([[commandPath,command],[testPath,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
