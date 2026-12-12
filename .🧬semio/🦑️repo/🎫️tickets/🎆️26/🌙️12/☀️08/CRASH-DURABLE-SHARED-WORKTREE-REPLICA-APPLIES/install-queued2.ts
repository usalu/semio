import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {chmod,mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {applyClassV1,loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const root="C:/semio",store=(JSON.parse(await readFile(join(root,".cache/f/machine.json"),"utf8")) as {storeRoot:string}).storeRoot;
const tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");
const {manifest,book,queue}=tables,jobs:{path:string;sha:string;exe:boolean;cls:number;ms:number}[]=[];
for(const id of queue.snapshot()){
 const path=book.name(id);if(path.startsWith(".git/")||path.startsWith(".cache/")||manifest.operationAt(id)!=="put")continue;
 if(existsSync(join(root,path)))continue;
 const e=manifest.entryAt(id);jobs.push({path,sha:e.sha256!,exe:e.executable===true,cls:applyClassV1(path),ms:manifest.ms[id]!});
}
jobs.sort((a,b)=>a.cls-b.cls||b.ms-a.ms);
let installed=0,failed=0,next=0;
const work=async()=>{for(;;){const job=jobs[next++];if(job===undefined)return;
 try{
  const bytes=await readFile(blobPathV1(store,job.sha));
  if(createHash("sha256").update(bytes).digest("hex")!==job.sha){failed++;console.log("BAD",job.path);continue;}
  const target=join(root,job.path);if(existsSync(target))continue;
  await mkdir(dirname(target),{recursive:true});
  const temp=`${target}.install-${process.pid}`;await writeFile(temp,bytes,{flag:"wx"});
  if(existsSync(target)){await import("node:fs/promises").then(m=>m.rm(temp));continue;}
  await rename(temp,target);if(job.exe)await chmod(target,0o755);installed++;
 }catch(error){failed++;console.log("FAIL",job.path,String(error).slice(0,80));}
}};
await Promise.all(Array.from({length:16},work));
console.log(JSON.stringify({candidates:jobs.length,installed,failed,at:new Date().toISOString()}));
