import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"house-wall-extra-set-rebase");
const full="zey-house-bcf-and-holed-vertical-extents";
type Row=[string,string,string,string];
const revisions=[["zcv-wall-name-fix","83570b400ce94d2d32630bdcf530fe60636d690d6bbb2f339c55b6d0a8a190f6","zcw-wall-extra-header","4209faa8b695ac83f35d45e6d187d2432c44b739e7958c0b064131f674fcb8d6"],["zcw-wall-extra-header","4209faa8b695ac83f35d45e6d187d2432c44b739e7958c0b064131f674fcb8d6","zcx-wall-extra-set","c2c8e6d8983470257ef4fd6f6619f36a9c28fe6981c505967b9ebf4a80f1ed68"]];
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
const inventory:Row[]=JSON.parse(verified(join(fullDir,"inventory.json"),"3da0f93352525ca32c01d07e80c04d0ebbd09311d014435ed9d8f616f37fc2a0").toString());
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
    if(!baseRows.some(([p,b,,staged])=>p===path&&b===live&&staged===pre) && !(live!==null && (path.endsWith("/🧬️schema/📸️snapshot/🦀️.rs") && pre==="9b79a665222cc3f8b70b79315d129ef0ece2a54d4f5a5dc10f40fffe36f2bc78" || path.endsWith("/🚪️io/📤️export/🏗️ifc/🦀️.rs") && pre==="5a9c5ec6ac1fe4ff452bb581e7edf3b8a2a818bf0be4b12c66bbe2c914e5eb6f") && verified(join(generated,base,"tree",path),pre).length>0))throw Error("Unbound patch ancestor "+path);
    const before=verified(join(generated,base,"tree",path),pre).toString();
    const nextBody=verified(join(generated,next,"tree",path),post).toString();
    const current=outputs.get(path)??original(path);
    outputs.set(path,{...current,body:merge(before,nextBody,current.body,path)});
  }
}
if(outputs.size!==3)throw Error("Unexpected combined patch width "+outputs.size);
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
