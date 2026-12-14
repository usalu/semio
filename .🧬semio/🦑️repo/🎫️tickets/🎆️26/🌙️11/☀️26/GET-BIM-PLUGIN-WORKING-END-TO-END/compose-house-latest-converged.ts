import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),base="zds-house-converged",id="zdt-house-classifications-and-version-zip";
const source=join(generated,base),target=join(generated,id),patchDir=join(generated,"house-classification-and-version-zip");
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function replace(body:string,before:string,after:string):string {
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
  const ours=hunks(before,next),theirs=hunks(before,other);
  for(const a of ours)for(const b of theirs)
    if(a.start===a.end ? b.start<=a.start&&a.start<=b.end :
      b.start===b.end ? a.start<=b.start&&b.start<=a.end : Math.max(a.start,b.start)<Math.min(a.end,b.end))
      throw Error("Overlapping edits "+path+" "+JSON.stringify([a.start,a.end,b.start,b.end]));
  const result=split(before);
  for(const {start,end,lines} of [...ours,...theirs].sort((a,b)=>b.start-a.start))result.splice(start,end-start,...lines);
  return result.join("");
}
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string|null,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"eb43d39adb3bc4c5c50a98e7322dc2f93b5ff2b9668785edd494acec01daa435").toString());
const updates:Row[]=JSON.parse(verified(join(patchDir,"updates.json"),"647a0bccb9085dd336e92e30460bd1943ec9288cbf43b5ee1d93e66239f560e3").toString());
const meta=JSON.parse(readFileSync(join(source,"stage.json"),"utf8"));
if(meta.id!==base||meta.deletes.length||Object.keys(meta.bases).length!==inventory.length)throw Error("Malformed ancestor");
const files=new Map<string,{row:Row,body:Buffer}>();
let deriveCount=0,patchCount=0;
for(const [path,live,post,owner] of inventory){
  if(files.has(path)||meta.bases[path]!==live||path.split("/").some(part=>[".","..",""].includes(part)))throw Error("Invalid stage path "+path);
  const staged=verified(join(source,"tree",path),post);
  let liveHash=live,body=staged,nextOwner=owner;
  if(path.endsWith("/🌱️value/✨️derive/⚙️expansion/🦀️.rs")&&live!==null){
    const peerSha="83a45324932edb7a6568412a7d96a8b3f660f48b5d093fa20eb110da40fdcfe4";
    const peer=verified(path,peerSha).toString();
    const before=verified(join(generated,"uk","base",live),live).toString();
    const strictness="    agree_with_serde(attrs, &out)?;\n";
    if(peer.includes(strictness)||!peer.includes("fn adopt_serde_strictness("))throw Error("Unexpected peer codec behavior");
    const shared=replace(before,strictness,"");
    const separated=replace(staged.toString(),
      "    let out = parse_declared_container_attrs(attrs)?;\n"+strictness+"    Ok(out)\n",
      "    parse_declared_container_attrs(attrs)\n");
    const combined=merge(shared,separated,peer,path);
    if(!combined.includes("fn parse_declared_container_attrs(")||!combined.includes("fn adopt_serde_strictness(")||combined.includes(strictness))
      throw Error("Did not preserve both derive behaviors");
    liveHash=peerSha;body=Buffer.from(combined);nextOwner="converged-value-derive";deriveCount++;
  }else if(live===null){
    if(existsSync(path))throw Error("Peer created expected absent source "+path);
  }else verified(path,live);
  const update=updates.find(([p])=>p===path);
  if(update){
    const [,expectLive,expectPrevious,newBody]=update;
    if(expectLive!==liveHash||expectPrevious!==hash(body))throw Error("Patch no longer fits "+path);
    body=verified(join(patchDir,"tree",path),newBody);nextOwner="house-classification-and-version-zip";patchCount++;
  }
  files.set(path,{row:[path,liveHash,hash(body),nextOwner],body});
}
if(deriveCount!==1||patchCount!==6)throw Error("Incomplete convergence");
const pending=mkdtempSync(target+"-");
for(const [path,{row,body}] of files){
  if(row[1]!==null)verified(path,row[1]);
  else if(existsSync(path))throw Error("Peer created expected absent source "+path);
  const out=join(pending,"tree",path);mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
}
const rows=[...files.values()].map(({row})=>row);
const manifest=JSON.stringify(rows,null,2)+"\n";
writeFileSync(join(pending,"inventory.json"),manifest);
writeFileSync(join(pending,"stage.json"),JSON.stringify({...meta,id,title:"House BIM Classification And Issued Version ZIP",bases:Object.fromEntries(rows.map(([p,live])=>[p,live]))},null,2)+"\n");
renameSync(pending,target);
console.log(JSON.stringify({paths:rows.length,updated:patchCount,inventory:hash(manifest)}));
