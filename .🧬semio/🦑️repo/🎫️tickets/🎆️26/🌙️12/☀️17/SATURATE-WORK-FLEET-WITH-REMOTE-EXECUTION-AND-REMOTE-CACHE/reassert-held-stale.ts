/** 📣️ One-shot remediation of a replica that holds stale puts back: for every path whose newest journal event is a put this replica held (`.cache/f/held-stale.jsonl`, row hlc and content equal to that event, row head equal to the bytes on disk), queues `{path,sha256,base}` in `.cache/f/reassert-queue.jsonl` and refreshes the stamp of the file (compare-and-swap on the hash), so the daemon publishes the held head as a deliberate revert (base = the stale content) that every receiver admits.
 * Usage: bun reassert-held-stale.ts <worktree> <store> [--apply] */
import {listOriginsV1,readHeadV1,readEventSpansV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {appendFile,chmod,copyFile,lstat,readFile,readdir,rename,rm} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join} from "node:path";
const [worktree,store]=process.argv.slice(2),apply=process.argv.includes("--apply");
const last=new Map<string,{hlc:string;operation:string;sha256?:string}>();
for(const origin of await listOriginsV1(store!)){
 const head=await readHeadV1(store!,origin);if(!head)continue;
 const names=(await readdir(join(store!,"v1","origins",origin,"segments")).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl")).map(name=>parseInt(name,10)).sort((a,b)=>a-b);
 const first=names.find(segment=>segment<=head.segment);if(first===undefined)continue;
 for(const event of (await readEventSpansV1(store!,origin,{segment:first,bytes:0},head.segment-first+1,head)).events){
  if(event.path.startsWith(".git/")||event.path.startsWith(".cache/"))continue;
  const known=last.get(event.path);if(!known||known.hlc<event.hlc)last.set(event.path,event);
 }
}
const held=(await readFile(join(worktree!,".cache/f/held-stale.jsonl"),"utf8")).trim().split("\n").filter(Boolean).map(line=>JSON.parse(line) as {path:string;hlc:string;sha256:string;head:string});
const rows=new Map<string,typeof held>();for(const row of held)rows.set(row.path,[...(rows.get(row.path)??[]),row]);
const hash=async(file:string):Promise<string|undefined>=>{try{return createHash("sha256").update(await readFile(file)).digest("hex");}catch{return undefined;}};
let queued=0,skipped=0;const queue:string[]=[];
for(const [path,event] of last){
 if(event.operation!=="put"||event.sha256===undefined)continue;
 const target=join(worktree!,...path.split("/")),here=await hash(target);
 if(here===undefined||here===event.sha256)continue;
 const row=(rows.get(path)??[]).filter(item=>item.hlc===event.hlc&&item.sha256===event.sha256).at(-1);
 if(row===undefined||row.head!==here){skipped++;continue;}
 queued++;
 if(!apply)continue;
 const staged=`${target}.reassert-${process.pid}`,mode=(await lstat(target)).mode&0o777;
 await copyFile(target,staged);await chmod(staged,mode);
 if(await hash(target)!==here){await rm(staged,{force:true});continue;}
 await rename(staged,target);
 queue.push(JSON.stringify({version:1,path,sha256:here,base:event.sha256,hlc:event.hlc}));
}
if(apply&&queue.length>0)await appendFile(join(worktree!,".cache","f","reassert-queue.jsonl"),`${queue.join("\n")}\n`);
console.log(JSON.stringify({apply,queued,skipped}));
