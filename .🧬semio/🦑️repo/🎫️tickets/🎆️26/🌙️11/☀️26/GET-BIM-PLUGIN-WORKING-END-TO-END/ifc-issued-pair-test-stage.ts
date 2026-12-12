import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"rv"), out=join(gen,"rx"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("rv changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("rv postimage changed: "+r.path);
const test="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs";
let source=Buffer.from(images.get(test)!).toString("utf8");
const anchor="#[test]\nfn bcf_selection_resolves_to_the_emitted_wall_in_both_ifc_schemas() {";
if(source.split(anchor).length!==2)throw Error("issued pair test anchor");
const addition=`
#[test]
fn issued_ifc_pair_rejects_changed_or_retired_sources_before_writing() {
    use semio_os_kernel::os_store::{SnapshotReadRegistryHandle, snapshot_read::SnapshotRead};
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::model_to_paired_artifacts;

    let model = std::sync::Arc::new(house());
    let mut edited = (*model).clone();
    edited.project.name.push_str(" edited");
    let edited = std::sync::Arc::new(edited);
    let registry = SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(1, [7; 32]));
    let read = SnapshotRead::new(model.clone(), registry.try_issue(model.clone()).expect("first lease"));
    let other = SnapshotRead::new(model.clone(), registry.try_issue(model.clone()).expect("second lease"));
    let different = SnapshotRead::new(edited.clone(), registry.try_issue(edited.clone()).expect("edited lease"));
    let mut retired = SnapshotRead::new(model.clone(), registry.try_issue(model.clone()).expect("retired lease"));
    assert!(retired.release_original_alias());
    let inferred = ModelInference::infer(model.as_ref()).expect("infers source model");
    let mut writer = StagedExport::new_issued(Schema::Ifc4, &read).expect("issued writer");
    let initial = writer.stage();
    for wrong in [&other, &different, &retired] {
        assert!(writer.step_issued(wrong, &inferred).expect("source refusal").is_err());
        assert!(writer.step_from_levels_issued(wrong, |_| None).expect("source refusal").is_err());
        assert!(writer.step_wall_issued(wrong, &inferred).is_err());
        assert!(writer.step_opening_issued(wrong, &inferred, None).is_err());
        assert_eq!(writer.stage(), initial);
    }
    assert!(writer.step(model.as_ref(), &inferred).expect("plain refusal").unwrap_err().contains("requires its source read"));
    assert!(writer.step_from_levels(model.as_ref(), |_| None).expect("plain refusal").unwrap_err().contains("requires its source read"));
    assert!(writer.step_wall(model.as_ref(), &inferred).unwrap_err().contains("requires its source read"));
    assert!(writer.step_opening(model.as_ref(), &inferred, None).unwrap_err().contains("requires its source read"));
    assert_eq!(writer.stage(), initial);

    let mut artifact = None;
    for _ in 0..1024 {
        if let Some(result) = writer.step_issued(&read, &inferred) { artifact = Some(result.expect("same-source IFC")); break; }
    }
    let artifact = artifact.expect("same-source IFC finished within the stage bound");
    for wrong in [&other, &different, &retired] {
        assert!(artifact.export_bcf_issued(wrong).is_err());
    }
    let bcf = artifact.export_bcf_issued(&read).expect("same-source BCF");
    let paired = model_to_paired_artifacts(Schema::Ifc4, model.as_ref()).expect("one-shot paired output");
    assert_eq!(artifact.bytes(), paired.ifc().bytes());
    assert_eq!(bcf, paired.bcf());
}

`;
source=source.replace(anchor,addition+anchor);
const modified=new Map([[test,source]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
