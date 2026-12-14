import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),base="zdr-house-din-and-version",id="zds-house-converged";
const source=join(generated,base),target=join(generated,id);
const sha=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(sha(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function blocks(text:string):Map<string,string> {
  const result=new Map<string,string>();
  for(const [index,entry] of text.split(/(?=^\[\[package\]\]\n)/m).entries()){
    const parts=[...entry.matchAll(/^(?:name|version|source) = "(.*)"$/gm)].map(value=>value[1]);
    if(index!==0&&(parts.length<2||parts.length>3))throw Error("Unexpected lock package block");
    const key=index===0?"header":JSON.stringify(parts);
    if(result.has(key))throw Error("Duplicate lock package "+key);
    result.set(key,entry);
  }
  return result;
}
const dependencyFixes=new Map([
 ["semio-s-artifact-bim-model-examples","semio-framework-value-retained-work"],
 ["semio-s-artifact-bim-model-viewer","semio-s-artifact-bim-model-storey-levels"],
]);
function mergeLock(old:string,staged:string,live:string,expected:number):string {
  const before=blocks(old),after=blocks(staged),current=blocks(live);
  const keys=new Set([...before.keys(),...after.keys()]);
  const changed=[...keys].filter(key=>before.get(key)!==after.get(key));
  if(changed.length!==expected)throw Error("Unexpected lock patch width");
  for(const key of changed){
    const dependency=dependencyFixes.get(JSON.parse(key)[0]);
    const src=before.get(key),dest=after.get(key);
    if(!dependency||!src||!dest||current.get(key)!==src)throw Error("Lock package changed concurrently "+key);
    const line=' "'+dependency+'",\n';
    if(dest.split(line).length!==2||dest.replace(line,"")!==src)throw Error("Unexpected lock package edit "+key);
    current.set(key,dest);
  }
  const combined=[...current.values()].join("");
  const check=blocks(combined),peer=blocks(live);
  for(const [key,body] of peer)if(!changed.includes(key)&&check.get(key)!==body)throw Error("Changed peer lock package "+key);
  return combined;
}
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string|null,string,string];
const rows:Row[]=JSON.parse(verified(join(source,"inventory.json"),"cbf6b0cb0b29b5b44c518320f0ace9fdf20248968a3965a18fdcbc410b047a6c").toString());
const meta=JSON.parse(readFileSync(join(source,"stage.json"),"utf8"));
if(meta.id!==base||meta.deletes.length||Object.keys(meta.bases).length!==rows.length)throw Error("Malformed ancestor");
const updated=new Map<string,{row:Row,body:Buffer}>();
let lockCount=0,testCount=0,geometryCount=0,exportTestCount=0;
function add(path:string,live:string|null,bytes:Buffer,owner:string):void {
  if(updated.has(path)||path.split("/").some(part=>[".","..",""].includes(part)))throw Error("Invalid stage path "+path);
  updated.set(path,{row:[path,live,sha(bytes),owner],body:bytes});
}
for(const [path,live,post,owner] of rows){
  if(meta.bases[path]!==live)throw Error("Source metadata mismatch");
  const staged=verified(join(source,"tree",path),post);
  if(live===null){
    if(existsSync(path))throw Error("Peer created expected absent source "+path);
    add(path,live,staged,owner);continue;
  }
  if(path.endsWith("🌎️hub/Cargo.lock")||path.endsWith("/🏗️ifc/Cargo.lock")){
    const hub=path.endsWith("🌎️hub/Cargo.lock");
    const expected=hub?"0b003d34a7d996abc58dfa365af8bb6dd3bae6d9e51c75053cda0e87aee82892":"e18bfe31421f5551ea6fde4a748ce534a8cac172a7f5e3c7c8778d0db54758f5";
    const original=verified(join(generated,"converge-originals",live),live).toString();
    const peer=verified(path,expected).toString();
    add(path,expected,Buffer.from(mergeLock(original,staged.toString(),peer,hub?2:1)),"converged-cargo-lock");
    lockCount++;continue;
  }
  if(path.endsWith("/💡️inference/🧪️tests/🔬️unit/🦀️.rs")){
    verified(path,"4223e1e8959e179f93fc841b064c9502c7f0b09b097fe1ff7aa836b2c855f835");
    const original=verified(join(generated,"converge-originals",live),live).toString();
    const changed=staged.toString();
    const marker="#[semio_framework_async_macros::async_test]\nasync fn checked_cold_";
    const cut=original.indexOf(marker);
    if(cut<0||original.indexOf(marker,cut+marker.length)>=0||original.slice(0,cut)!==changed.slice(0,cut))
      throw Error("Inference patch extends beyond its original refusal tests");
    const newPath=join(dirname(path),"🔬️public.rs");
    const peerSha="cb4bce08005de8dac9b5547c72a885390b21224c96c78e1b94746300f27e1669";
    const peer=verified(newPath,peerSha).toString();
    const restored=changed.slice(cut).trimEnd();
    for(const test of ["checked_cold_plan_refusal_preserves_absence_and_allows_reference_retry","checked_cold_node_refusal_preserves_absence_and_allows_reference_retry"]){
      if(peer.includes(test)||restored.split("async fn "+test+"()").length!==2)throw Error("Inference test already present or missing");
    }
    for(const dependency of ["struct EditSnapshot", "struct EditSum", "fn diff_fixture()"])
      if(!peer.includes(dependency))throw Error("Missing test fixture "+dependency);
    add(newPath,peerSha,Buffer.from(peer.trimEnd()+"\n\n"+restored+"\n"),"converged-inference-refusal-tests");
    testCount++;continue;
  }
  if(path.endsWith("/📐️geometry/🔺️triangulation/🦀️.rs")){
    const peerSha="a34427c5ad5be9c9baf61763df67cca8ba59f7b82d5f39f970f78e698fe61e1f";
    const peer=verified(path,peerSha).toString();
    const before=verified(join(generated,"xx","base",live),live).toString();
    const paid=staged.toString();
    const start="/// 🗃️ Editable, externally funded storage";
    const end="struct BufferedEarClip<'a>";
    const lo=paid.indexOf(start),hi=paid.indexOf(end,lo);
    const predStart=paid.indexOf("/// 🧭️ Applies the triangulator's half-area orientation decision.");
    const predEnd=paid.indexOf("\n\nstruct Nodes",predStart);
    if(lo<0||hi<=lo||predStart<0||predEnd<=predStart||!before.includes(start)||peer.includes("EarClipper")||!peer.includes("fn is_ear("))
      throw Error("Triangulator convergence boundaries changed");
    const cursor=join(dirname(path),"⏳️cursor","🦀️.rs");
    if(existsSync(cursor))throw Error("Peer created the paid triangulator module");
    const opening="fn is_ear(points: &[Point], nodes: &Nodes, ear: usize) -> bool {";
    if(peer.split(opening).length!==2)throw Error("Warm triangulator opening moved");
    const importCursor='#[path = "⏳️cursor/🦀️.rs"]\nmod paid_cursor;\npub use paid_cursor::{EarClipEdit, EarClipPlan, EarClipPreviewError, EarClipRead, EarClipStorage, EarClipper, ring_twice_area_is_positive};\n\n';
    const moduleText="//! 🔺️ Paid cursor and preview over the triangulator's exact linked-ring operations.\nuse super::{Point, cross2, in_triangle};\n\n"+paid.slice(predStart,predEnd).trimEnd()+"\n\n"+paid.slice(lo,hi).trimEnd()+"\n";
    add(path,peerSha,Buffer.from(peer.replace(opening,()=>importCursor+opening)),"converged-triangulation-root");
    add(cursor,null,Buffer.from(moduleText),"converged-paid-triangulation-module");
    geometryCount++;continue;
  }
  if(path.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs")){
    const peerSha="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
    const peer=verified(path,peerSha).toString();
    const before=verified(join(generated,"converge-originals",live),live).toString();
    const split=(s:string)=>s.match(/[^\n]*\n|[^\n]+$/g)??[];
    type Hunk={start:number,end:number,lines:string[]};
    function hunks(after:string):Hunk[]{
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
    const ours=hunks(staged.toString()),theirs=hunks(peer);
    for(const a of ours)for(const b of theirs)
      if(a.start===a.end ? b.start<=a.start&&a.start<=b.end :
        b.start===b.end ? a.start<=b.start&&b.start<=a.end : Math.max(a.start,b.start)<Math.min(a.end,b.end))
        throw Error("Overlapping export model test changes");
    const result=split(before);
    for(const {start,end,lines} of [...ours,...theirs].sort((a,b)=>b.start-a.start))result.splice(start,end-start,...lines);
    const combined=result.join("");
    if(!combined.includes("spatial IFC must retire its original work")||!combined.includes("OriginalBcfPagedVersion"))
      throw Error("Missing peer or staged IFC regression");
    add(path,peerSha,Buffer.from(combined),"converged-bim-export-tests");
    exportTestCount++;continue;
  }
  verified(path,live);
  add(path,live,staged,owner);
}
if(lockCount!==2||testCount!==1||geometryCount!==1||exportTestCount!==1||updated.size!==rows.length+1)throw Error("Missing convergence scope");
const pending=mkdtempSync(target+"-");
const outRows=[...updated.values()].map(({row})=>row).sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0);
for(const [path,{row,body}] of updated){if(row[1]!==null)verified(path,row[1]);const out=join(pending,"tree",path);mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);}
const inventory=JSON.stringify(outRows,null,2)+"\n";
writeFileSync(join(pending,"inventory.json"),inventory);
writeFileSync(join(pending,"stage.json"),JSON.stringify({...meta,id,title:"House BIM Candidate With Converged Upstream Sources",bases:Object.fromEntries(outRows.map(([p,live])=>[p,live]))},null,2)+"\n");
renameSync(pending,target);
console.log(JSON.stringify({paths:outRows.length,inventory:sha(inventory),lockCount,testCount,geometryCount,exportTestCount}));
