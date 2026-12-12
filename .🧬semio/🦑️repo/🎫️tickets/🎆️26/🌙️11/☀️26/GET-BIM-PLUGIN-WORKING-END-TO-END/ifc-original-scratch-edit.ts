import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const apply=process.argv.includes("--apply"), root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), out=join(gen,"copy-scratch");
const base="🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/";
const paths=[base+"🦀️.rs",base+"🧪️tests/🦀️.rs"];
const pins=["ead7656ad2d75c38f9fd3fd0aa7b22a3ef57d2007307ac26a3fd51d9077cf884","d643c7edd92cadc47290207fea96c8fee719345f5274983555746683ea080bf1"];
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("triangulation preimage custody already exists");
const before=new Map(paths.map((path,index)=>{
 if(!lstatSync(resolve(root,path)).isFile())throw Error("framework path must be a regular source file");
 const bytes=readFileSync(resolve(root,path));
 if(sha(bytes)!==pins[index])throw Error("framework preimage changed: "+path);
 return [path,bytes];
}));
const previous=before.get(paths[0])!.toString("utf8"), previousTests=before.get(paths[1])!.toString("utf8");
const anchor="    pub(super) fn publish_output_step";
if(previous.split(anchor).length!==2)throw Error("row publication anchor changed");
const next=previous.replace(anchor,readFileSync(join(import.meta.dir,"ifc-original-scratch-edit.rs.in"),"utf8")+anchor);
const nextTests=previousTests.trimEnd()+"\n\n"+readFileSync(join(import.meta.dir,"ifc-original-scratch-edit-test.rs.in"),"utf8");
const output=new Map([[paths[0],next],[paths[1],nextTests]]);
const patch=[...output].map(([path,data])=>{
 const olds=before.get(path)!.toString("utf8").slice(0,-1).split("\n"), news=data.slice(0,-1).split("\n");
 return ["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+olds.length+" +1,"+news.length+" @@",...olds.map(l=>"-"+l),...news.map(l=>"+"+l),""].join("\n");
}).join("");
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const verified=applyToolingPatchImagesV1(before,patch);
const rows=paths.map((path,index)=>{
 const post=sha(verified.get(path)!);
 if(post!==sha(output.get(path)!))throw Error("postimage changed: "+path);
 return {path,pre:pins[index],post};
});
for(const [path,bytes] of verified){
 const parsed=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustfmt","--edition","2021","--emit","stdout"],{stdin:new Blob([bytes]),stdout:"ignore",stderr:"pipe"});
 if(parsed.exitCode!==0)throw Error(path+": "+parsed.stderr.toString());
}
if(apply){
 mkdirSync(out);
 writeFileSync(join(out,"input.patch"),patch,{flag:"wx"});
 writeFileSync(join(out,"sources.json"),JSON.stringify(rows,null,2)+"\n",{flag:"wx"});
 for(const [index,row] of rows.entries()){
  const mode=lstatSync(resolve(root,row.path)).mode&0o777;
  writeFileSync(join(out,index+".before"),before.get(row.path)!,{flag:"wx",mode});
  writeFileSync(join(out,index+".after"),verified.get(row.path)!,{flag:"wx",mode});
 }
 for(const row of rows)if(sha(readFileSync(resolve(root,row.path)))!==row.pre)throw Error("source changed during preparation: "+row.path);
 for(const [index,row] of rows.entries()){
  const path=resolve(root,row.path);
  if(sha(readFileSync(path))!==row.pre)throw Error("source changed before write: "+row.path);
  renameSync(join(out,index+".after"),path);
 }
 for(const row of rows)if(sha(readFileSync(resolve(root,row.path)))!==row.post)throw Error("source changed after write: "+row.path);
}
console.log(JSON.stringify({applied:apply,patchSha256:sha(patch),rows}));
