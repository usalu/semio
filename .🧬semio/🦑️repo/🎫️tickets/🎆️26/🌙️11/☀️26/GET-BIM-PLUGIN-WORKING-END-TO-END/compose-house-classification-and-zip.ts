import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"house-classification-and-version-zip");
const full="zds-house-converged";
type Row=[string,string,string,string];
const revisions=[
  ["zci-classification","25f2ad2ef018edb3ddcb7f8358d9e9d7c09ad611ad711419a753a5e27bd44028","zcj-classification-rest","b9904e00ab17a65303ffaa365d63adab552a62b0848314de37217e1f1be7bf03"],
  ["zcx-bcf-version-paged","ff45b81d23858213a6d8626c092be2a63db5546896df9bfbc276c51cdb0c8af4","zcy-bcf-version-zip","040c4a1f45e3ef936e2b2a15e949a8c4855fba7eefbc40cdc06e20fc67a598dc"],
];
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function patch(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected transition scope for "+before);
  return body.replace(before,()=>after);
}
const split=(s:string)=>s.match(/[^\n]*\n|[^\n]+$/g)??[];
type Hunk={start:number,end:number,lines:string[]};
function hunks(before:string,after:string):Hunk[]{
  let at=0,active:Hunk|undefined;
  const result:Hunk[]=[];
  for(const part of diffLines(before,after)){
    const lines=split(part.value);
    if(!part.added&&!part.removed){if(active)result.push(active);active=undefined;at+=lines.length;continue;}
    active??={start:at,end:at,lines:[]};
    if(part.removed){at+=lines.length;active.end=at;}else active.lines.push(...lines);
  }
  if(active)result.push(active);
  return result;
}
function merge(before:string,next:string,other:string,path:string):string {
  if(before===other)return next;
  const ours=hunks(before,next),theirs=hunks(before,other);
  for(const a of ours)for(const b of theirs)
    if(a.start===a.end ? b.start<=a.start&&a.start<=b.end :
      b.start===b.end ? a.start<=b.start&&b.start<=a.end : Math.max(a.start,b.start)<Math.min(a.end,b.end))
      throw Error("Overlapping local stage changes "+path+" "+JSON.stringify([a.start,a.end,b.start,b.end]));
  const result=split(before);
  for(const {start,end,lines} of [...ours,...theirs].sort((a,b)=>b.start-a.start))result.splice(start,end-start,...lines);
  return result.join("");
}
if(existsSync(target))throw Error("Destination exists");
const fullDir=join(generated,full);
const inventory:Row[]=JSON.parse(verified(join(fullDir,"inventory.json"),"eb43d39adb3bc4c5c50a98e7322dc2f93b5ff2b9668785edd494acec01daa435").toString());
const outputs=new Map<string,{live:string,base:string,body:string}>();
function original(path:string){
  const entry=inventory.find(([relative])=>relative===path);
  if(!entry)throw Error("Stage path not in pinned inventory "+path);
  const [,live,post]=entry;
  verified(path,live);
  return {live,base:post,body:verified(join(fullDir,"tree",path),post).toString()};
}
for(const [base,basePin,next,nextPin] of revisions){
  const baseRows:Row[]=JSON.parse(verified(join(generated,base,"updates.json"),basePin).toString());
  const updates:Row[]=JSON.parse(verified(join(generated,next,"updates.json"),nextPin).toString());
  for(const [path,live,pre,post] of updates){
    if(!baseRows.some(([p,b,,staged])=>p===path&&b===live&&staged===pre))throw Error("Unbound patch ancestor "+path);
    const before=verified(join(generated,base,"tree",path),pre).toString();
    const nextBody=verified(join(generated,next,"tree",path),post).toString();
    const current=outputs.get(path)??original(path);
    outputs.set(path,{...current,body:merge(before,nextBody,current.body,path)});
  }
}
for(const path of ["🧰️framework/🔨️modules/🗜️deflate/🛫️encode/⏳️cursor/🦀️.rs","🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🦀️.rs"]){
  const current=original(path);
  let body=current.body;
  if(path.includes("/⏳️cursor/")){
    const a=body.indexOf("impl<S: OwnedDeflateSource> OwnedDeflate<S>");
    if(a<0)throw Error("Missing Deflate source owner");
    let paid=body.slice(a);
    paid=patch(paid,
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }\n        let owner = Self",
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }\n        let owner = Self");
    paid=patch(paid,
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }\n        let source = self.source.take()",
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }\n        let source = self.source.take()");
    body=body.slice(0,a)+paid;
  }else{
    const a=body.indexOf("impl<S: crate::OwnedDeflateSource> IssuedDeflatedEntry<S>");
    const b=body.indexOf("\n///",body.indexOf("pub fn terminal_is_empty(&self)",a));
    if(a<0||b<=a)throw Error("Missing ZIP source owner");
    let paid=body.slice(a,b);
    paid=patch(paid,
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }\n        let name = self.name.take()",
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }\n        let name = self.name.take()");
    paid=patch(paid,
      "if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }\n        Ok(self.name.take().map",
      "if self.name.is_none() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }\n        Ok(self.name.take().map");
    body=body.slice(0,a)+paid+body.slice(b);
  }
  outputs.set(path,{...current,body});
}
if(outputs.size!==6)throw Error("Unexpected combined patch width "+outputs.size);
const pending=mkdtempSync(target+"-");
const rows:Row[]=[];
for(const [path,{live,base,body}] of outputs){
  verified(path,live);
  const out=join(pending,"tree",path);
  mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
  rows.push([path,live,base,hash(body)]);
}
const manifest=JSON.stringify(rows)+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:rows.length}));
