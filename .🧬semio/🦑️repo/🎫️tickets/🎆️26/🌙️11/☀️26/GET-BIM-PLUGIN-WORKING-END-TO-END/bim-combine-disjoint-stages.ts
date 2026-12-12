import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const root=process.cwd();
const generated=join(import.meta.dir,"🗑️generated");
const [base,left,right,target]=process.argv.slice(2);
if(![base,left,right,target].every(name=>typeof name==="string"&&/^[a-z0-9]{2}$/.test(name)))throw Error("exact stage names required");
const out=join(generated,target!);
if(existsSync(out))throw Error("target stage exists");
const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex");
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
type Row={path:string;pre:string;post:string};

function readStage(name:string){
 const directory=join(generated,name);
 const desc=JSON.parse(readFileSync(join(directory,"patch-stage.json"),"utf8"));
 const patch=readFileSync(join(directory,"input.patch"),"utf8");
 if(sha(patch)!==desc.patchSha256)throw Error("patch changed: "+name);
 const rows:Map<string,Row>=new Map(desc.files.map((row:Row)=>[row.path,row]));
 const before=new Map<string,Uint8Array>();
 for(const [path,row] of rows){
  const bytes=readFileSync(resolve(root,path));
  if(sha(bytes)!==row.pre)throw Error("preimage changed: "+path);
  before.set(path,bytes);
 }
 const images=applyToolingPatchImagesV1(before,patch);
 const sections=patch.split(/(?=^diff --git )/mu).filter(Boolean);
 const byPath=new Map<string,string>();
 for(const path of rows.keys()){
  const matched=sections.filter(section=>section.startsWith("diff --git a/"+path+" b/"+path+"\n"));
  if(matched.length!==1||sha(images.get(path)!)!==rows.get(path)!.post)throw Error("postimage changed: "+path);
  byPath.set(path,matched[0]!);
 }
 if(byPath.size!==sections.length)throw Error("unclaimed patch section");
 for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
 return {desc,rows,before,byPath};
}
const original=readStage(base!),a=readStage(left!),b=readStage(right!);
const pins=JSON.stringify(original.desc.inputs);
if(JSON.stringify(a.desc.inputs)!==pins||JSON.stringify(b.desc.inputs)!==pins)throw Error("input authority changed");
const paths=[...new Set([...original.rows.keys(),...a.rows.keys(),...b.rows.keys()])].sort();
const combined=new Map<string,Uint8Array>();
const rows:Row[]=[];
const parts:string[]=[];
for(const path of paths){
 const prev=original.rows.get(path);
 const one=a.rows.get(path),two=b.rows.get(path);
 if(prev&&(!one||!two))throw Error("source path unexpectedly removed: "+path);
 const changedA=one!==undefined&&one.post!==prev?.post;
 const changedB=two!==undefined&&two.post!==prev?.post;
 if(changedA&&changedB&&one.post!==two.post)throw Error("both stages changed: "+path);
 const chosen=changedA?a:changedB?b:original;
 const row=chosen.rows.get(path)!;
 const before=chosen.before.get(path)!;
 if((one&&one.pre!==row.pre)||(two&&two.pre!==row.pre)||(prev&&prev.pre!==row.pre))throw Error("divergent preimage: "+path);
 combined.set(path,before);
 rows.push(row);
 parts.push(chosen.byPath.get(path)!);
}
const patch=parts.join("");
const result=applyToolingPatchImagesV1(combined,patch);
for(const row of rows)if(sha(result.get(row.path)!)!==row.post)throw Error("combined postimage changed: "+row.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),patch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...original.desc,patchSha256:sha(patch),files:rows},null,2)+"\n");
console.log(JSON.stringify({entries:rows.length,inputs:original.desc.inputs?.length??0,patchSha256:sha(patch)}));
