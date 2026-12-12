import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const apply=process.argv.includes("--apply"), root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), out=join(gen,"copy-scratch-three");
const base="🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/";
const paths=[base+"🦀️.rs",base+"🧪️tests/🦀️.rs"];
const pins=["22350148f84b89731d5cc227a9efc99b2b4174386d1a5b92fc102a952e4fff52","34c5c9c2a15f2c272f7f59e4b4f7964aa2d4e6a63da00ec18424551187b1da9a"];
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("triangulation preimage custody already exists");
const before=new Map(paths.map((path,index)=>{
 if(!lstatSync(resolve(root,path)).isFile())throw Error("framework path must be a regular source file");
 const bytes=readFileSync(resolve(root,path));
 if(sha(bytes)!==pins[index])throw Error("framework preimage changed: "+path);
 return [path,bytes];
}));
const previous=before.get(paths[0])!.toString("utf8"), previousTests=before.get(paths[1])!.toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
let next=once(previous,"Replaces up to two already published scratch rows","Replaces up to three already published scratch rows");
next=once(next,"edits.is_empty() || edits.len()>2 || (edits.len()==2 && edits[0].0==edits[1].0)","edits.is_empty() || edits.len()>3\n            || edits.iter().enumerate().any(|(i,(ordinal,_))|edits[..i].iter().any(|(other,_)|ordinal==other))");
next=once(next,"let mut paths=[0;2];","let mut paths=[0;3];");
let nextTests=once(previousTests,"let grant=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:256","let grant=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:256");
nextTests=once(nextTests,"    caller.cancel().cancel().await;\n    assert!(!turn(&mut caller,grant,|cx|values.replace_copy_rows_step",`    assert!(turn(&mut caller,grant,|cx|values.publish_step(1,&mut Some(23),cx)).0);
    let three=[(0,29),(1,31),(2,37)];
    let partial=RetainedCloneGrant{maximum_items:2,..grant};
    assert!(!turn(&mut caller,partial,|cx|values.replace_copy_rows_step(&three,cx)).0);
    assert_eq!((values.get(0),values.get(1),values.get(2)),(Some(&7),Some(&23),Some(&19)));
    assert!(turn(&mut caller,grant,|cx|values.replace_copy_rows_step(&three,cx)).0);
    assert_eq!((values.get(0),values.get(1),values.get(2)),(Some(&29),Some(&31),Some(&37)));
    caller.cancel().cancel().await;
    assert!(!turn(&mut caller,grant,|cx|values.replace_copy_rows_step`);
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
