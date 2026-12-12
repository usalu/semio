import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"ry"), out=join(gen,"rz"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("ry changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("ry postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", test=base+"🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,160));return s.replace(a,b)};
let a=Buffer.from(images.get(ifc)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
a=once(a,'#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq)]\npub struct IfcExportArtifact {','#[derive(semio_framework_value::RetireOwned, Clone)]\npub struct IfcExportArtifact {');
a=once(a,'impl IfcExportArtifact {',`impl std::fmt::Debug for IfcExportArtifact {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("IfcExportArtifact").field("bytes", &self.bytes).field("authored_guids", &self.authored_guids).field("notes", &self.notes).finish()
    }
}

impl PartialEq for IfcExportArtifact {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes && self.authored_guids == other.authored_guids && self.notes == other.notes
    }
}

impl IfcExportArtifact {`);
b=once(b,'    assert_eq!(artifact.bytes(), paired.ifc().bytes());\n    assert_eq!(bcf, paired.bcf());',`    assert_eq!(&artifact, paired.ifc());
    assert_eq!(artifact.bytes(), paired.ifc().bytes());
    assert!(!format!("{artifact:?}").contains("source: Some("));
    assert_eq!(bcf, paired.bcf());`);
const modified=new Map([[ifc,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
