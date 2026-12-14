import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"tv"), out=join(gen,"tx"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const test="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs";
let source=Buffer.from(images.get(test)!).toString("utf8");
source += `
#[test]
fn issued_wall_placement_resolves_only_the_emitted_wall_product_reference() {
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{Ifc, Schema, rf, unset};

    let mut ifc = Ifc::in_schema(Schema::Ifc2x3, "author", "organization", 0.0);
    let axis = ifc.axis3([0.0, 0.0, 0.0], None, None);
    let first = ifc.place(None, axis);
    let second = ifc.place(None, axis);
    let wall = ifc.rooted("IFCWALL", "first", "First", "", vec![unset(), rf(first), unset(), unset()]);
    let other = ifc.rooted("IFCWALLSTANDARDCASE", "second", "Second", "", vec![unset(), rf(second), unset(), unset()]);
    let beam = ifc.rooted("IFCBEAM", "beam", "Beam", "", vec![unset(), rf(first), unset(), unset()]);
    let malformed = ifc.rooted("IFCWALL", "bad", "Bad", "", vec![unset(), unset(), unset(), unset()]);

    assert_ne!(first, second);
    assert_eq!(ifc.wall_placement(wall), Some(first));
    assert_ne!(ifc.wall_placement(wall), Some(second));
    assert_eq!(ifc.wall_placement(other), Some(second));
    assert_eq!(ifc.wall_placement(beam), None);
    assert_eq!(ifc.wall_placement(malformed), None);
    assert_eq!(ifc.wall_placement(0), None);
    assert_eq!(ifc.wall_placement(u64::MAX), None);
}
`;
const modified=new Map([[test,source]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
