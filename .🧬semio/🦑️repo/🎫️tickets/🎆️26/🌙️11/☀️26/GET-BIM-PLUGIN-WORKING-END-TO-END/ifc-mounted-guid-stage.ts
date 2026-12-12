import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"q0"), out=join(gen,"q1"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("q0 changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("q0 postimage changed: "+r.path);
const file="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
let source=Buffer.from(images.get(file)!).toString("utf8");
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
source=once(source,`    for cancel_during_writer in [false, true] {
        let snapshot = Arc::new(demo());`,`    for cancel_during_writer in [false, true] {
        let model: ModelSnapshot = semio_framework_pack_json::from_json_str(
            include_str!("../../../../../🖼️assets/🏡️house/📸️snapshot.json"),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).expect("the pinned shipped House decodes");
        let snapshot = Arc::new(model);`);
const oldzip=`                    assert!(bytes.starts_with(b"PK\\x03\\x04"), "actual BCF zip bytes");`;
const zip=`                    let document = semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::bcf::read_document(&bytes)
                        .expect("mounted export is a valid BCF archive");
                    let issue = snapshot.issues.get("is-1").expect("shipped House headroom issue");
                    assert_eq!(issue.elements, ["sr-main", "w-b-south"]);
                    let ifc = ifc::model_to_artifact(Schema::Ifc4, snapshot.as_ref()).expect("independent IFC4 emission");
                    let expected: Vec<String> = issue.elements.iter().map(|id|
                        ifc.authored_guids().get(id).expect("issue element was emitted into IFC4").clone()
                    ).collect();
                    assert_eq!(expected.len(), 2);
                    assert_ne!(expected[0], expected[1]);
                    let topic = document.topics.iter().find(|topic| topic.title == issue.title)
                        .expect("mounted BCF includes the authored headroom issue");
                    assert_eq!(topic.viewpoints.len(), 1);
                    assert_eq!(topic.viewpoints[0].selection, expected);
                    assert_eq!(topic.viewpoints[0].exceptions, expected);`;
source=once(source,oldzip,zip);
const old=Buffer.from(before.get(file)!).toString("utf8");if(!old.endsWith("\n")||!source.endsWith("\n")||old.includes("\r")||source.includes("\r"))throw Error("line endings");
const x=old.slice(0,-1).split("\n"),y=source.slice(0,-1).split("\n");
const sec=`diff --git a/${file} b/${file}\n--- a/${file}\n+++ b/${file}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("");
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>part.startsWith(`diff --git a/${file} b/${file}\n`)?(count++,sec):part).join("");
if(count!==1)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(r.path!==file&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,fixture:files.find((r:{path:string})=>r.path===file),verified:true}));
