import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"ql"), out=join(gen,"qp"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("ql changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("ql postimage changed: "+r.path);
const file="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs";
let source=Buffer.from(images.get(file)!).toString("utf8");
const marker="#[test]\nfn pure_pairs_follow_the_current_snapshot_even_when_ids_are_unchanged() {";
if(source.split(marker).length!==2)throw Error("test anchor");
const addition=`
#[test]
fn stale_ifc_artifact_refuses_an_edited_model_with_the_same_selected_ids() {
    use crate::standards::v1::subsets::any::io::export::ifc::model_to_artifact;
    use super::{from_json_str, JsonMemberPolicy, ModelSnapshot};
    let model: ModelSnapshot = from_json_str(
        include_str!("../../../../../🖼️assets/🏡️house/📸️snapshot.json"),
        JsonMemberPolicy::Reject,
    ).expect("the pinned shipped House decodes");
    let issue = model.issues.get("is-1").expect("headroom issue");
    assert_eq!(issue.elements, ["sr-main", "w-b-south"]);
    let original = model_to_artifact(Schema::Ifc4, &model).expect("original IFC4");
    let mut edited = model.clone();
    edited.walls.get_mut("w-b-south").expect("selected wall").name.push_str(" edited");
    let current = model_to_artifact(Schema::Ifc4, &edited).expect("edited IFC4");
    assert_ne!(original.bytes(), current.bytes(), "the selected IFC product actually changed");
    for id in &issue.elements {
        assert_eq!(original.authored_guids().get(id), current.authored_guids().get(id), "same IDs alone cannot prove the snapshot");
    }
    assert!(original.export_bcf(&edited).is_err(), "a stale IFC artifact must refuse another snapshot");
}
`;
source=source.replace(marker,addition+"\n"+marker);
const old=Buffer.from(before.get(file)!).toString("utf8");if(!old.endsWith("\n")||!source.endsWith("\n")||old.includes("\r")||source.includes("\r"))throw Error("line endings");
const x=old.slice(0,-1).split("\n"),y=source.slice(0,-1).split("\n");
const sec=`diff --git a/${file} b/${file}\n--- a/${file}\n+++ b/${file}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("");
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>part.startsWith(`diff --git a/${file} b/${file}\n`)?(count++,sec):part).join("");
if(count!==1)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(r.path!==file&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,fixture:files.find((r:{path:string})=>r.path===file),verified:true,expectedRed:true}));
