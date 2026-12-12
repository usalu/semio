import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {resolve, join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"qu"), out=join(gen,"qv");
if(existsSync(out))throw Error("product stage already exists");
const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const all:Row[]=desc.files;
const framework=all.filter(row=>row.path.startsWith("🧰️framework/🔨️modules/📐️geometry/🌙️bulge/"));
const files=all.filter(row=>row.path.startsWith("✏️s/"));
if(framework.length!==2||files.length!==28||files.length+framework.length!==all.length)throw Error("unexpected stage scope");
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("candidate patch changed");
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const before=new Map(all.map(row=>{
 const path=resolve(root,row.path);
 if(!lstatSync(path).isFile())throw Error("source path is not a regular file: "+row.path);
 const bytes=readFileSync(path);
 if(sha(bytes)!==row.pre)throw Error("source preimage changed: "+row.path);
 return [row.path,bytes];
}));
const after=applyToolingPatchImagesV1(before,patch);
for(const row of all)if(sha(after.get(row.path)!)!==row.post)throw Error("source postimage changed: "+row.path);
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input source changed: "+input.path);
const parts=patch.split(/(?=^diff --git )/mu);
const product=parts.filter(part=>part.startsWith("diff --git a/✏️s/")).join("");
const frameworkPatch=parts.filter(part=>part.startsWith("diff --git a/🧰️framework/")).join("");
const replay=applyToolingPatchImagesV1(new Map(files.map(row=>[row.path,before.get(row.path)!])),product);
for(const row of files)if(sha(replay.get(row.path)!)!==row.post)throw Error("product split changed: "+row.path);
const draft=join(gen,"qv-framework");
if(existsSync(draft))throw Error("local preimage custody already exists");
mkdirSync(draft);
writeFileSync(join(draft,"framework.patch"),frameworkPatch,{flag:"wx"});
writeFileSync(join(draft,"sources.json"),JSON.stringify(framework,null,2)+"\n",{flag:"wx"});
for(const [index,row] of framework.entries()){
 const path=resolve(root,row.path);
 const mode=lstatSync(path).mode & 0o777;
 writeFileSync(join(draft,index+".before"),before.get(row.path)!,{flag:"wx",mode});
 writeFileSync(join(draft,index+".after"),after.get(row.path)!,{flag:"wx",mode});
}
for(const row of framework)if(sha(readFileSync(resolve(root,row.path)))!==row.pre)throw Error("framework changed during preparation: "+row.path);
for(const [index,row] of framework.entries()){
 const path=resolve(root,row.path);
 if(sha(readFileSync(path))!==row.pre)throw Error("framework changed before write: "+row.path);
 renameSync(join(draft,index+".after"),path);
}
for(const row of framework)if(sha(readFileSync(resolve(root,row.path)))!==row.post)throw Error("framework changed after write: "+row.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),product,{flag:"wx"});
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,files,patchSha256:sha(product)},null,2)+"\n",{flag:"wx"});
console.log(JSON.stringify({framework,productEntries:files.length,patchSha256:sha(product)}));
