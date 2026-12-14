import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"house-bcf-archive-queue-rebase");
const full="zed-house-bcf-funded-names";
type Row=[string,string|null,string,string];
const revisions=[["house-bcf-zip-members","5085fe5bfd361fd4f2f4b4e372d1e45c703a1312e0e4d800f8516b3a0807d452","zeb-bcf-archive-queue","a271b67d7987f32162c96addbab4829786912c5ae559f55ff590436783a26879"]];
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
const inventory:Row[]=JSON.parse(verified(join(fullDir,"inventory.json"),"e24a89803a6409ddfaaa533c9d1696230303135e771de19368f86e183c02bb85").toString());
const outputs=new Map<string,{live:string|null,base:string,body:string}>();
function original(path:string){
  const entry=inventory.find(([relative])=>relative===path);
  if(!entry)throw Error("Stage path not in pinned inventory "+path);
  const [,live,post]=entry;
  if(live===null){if(existsSync(path))throw Error("Upstream created staged path "+path);}else verified(path,live);
  return {live,base:post,body:verified(join(fullDir,"tree",path),post).toString()};
}
for(const [base,basePin,next,nextPin] of revisions){
  const baseRows:Row[]=JSON.parse(verified(join(generated,base,"updates.json"),basePin).toString());
  const updates:Row[]=JSON.parse(verified(join(generated,next,"updates.json"),nextPin).toString());
  for(const [path,live,pre,post] of updates){
    const direct=baseRows.some(([p,b,,staged])=>p===path&&b===live&&staged===pre);
    const ancestor=direct?base:"zea-house-bcf-paged-viewpoint";
    if(!direct){
      const fallback:Row[]=JSON.parse(verified(join(generated,ancestor,"inventory.json"),"0764d54e789bae4665a83fd7e0677a991ee37e6041a06d54f657b265a8af3dcd").toString());
      if(!fallback.some(([p,b,staged])=>p===path&&b===live&&staged===pre))throw Error("Unbound patch ancestor "+path);
    }
    const before=verified(join(generated,ancestor,"tree",path),pre).toString();
    const nextBody=verified(join(generated,next,"tree",path),post).toString();
    const current=outputs.get(path)??original(path);
    outputs.set(path,{...current,body:merge(before,nextBody,current.body,path)});
  }
}
if(outputs.size!==3)throw Error("Unexpected combined patch width "+outputs.size);
const pending=mkdtempSync(target+"-");
const rows:Row[]=[];
for(const [path,{live,base,body}] of outputs){
  if(live===null){if(existsSync(path))throw Error("Upstream created staged path "+path);}else verified(path,live);
  const out=join(pending,"tree",path);
  mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
  rows.push([path,live,base,hash(body)]);
}
const manifest=JSON.stringify(rows)+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:rows.length}));
