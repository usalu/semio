/** 🧹️ One-shot sweep of the disk content of the manifests of every worker against the coordinator: reads the manifest-class files (`Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`) of the worktree through the read-only gate verb `read` and prints `{origin, path, worker, coordinator}` for every difference as JSON lines.
 * Usage: bun worker-disk-sweep.ts <worktree> <out.jsonl> [origin...] */
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,appendFileSync,existsSync} from "node:fs";
import {spawn,spawnSync} from "node:child_process";
import {join,basename} from "node:path";
const [worktree,out,...only]=process.argv.slice(2);
const names=new Set(["Cargo.toml","Cargo.lock","package.json","📋️project.json"]);
const listed=[...spawnSync("git",["-C",worktree!,"ls-files","-z"],{maxBuffer:1<<28}).stdout.toString().split("\0"),...spawnSync("git",["-C",worktree!,"ls-files","-z","-o","--exclude-standard"],{maxBuffer:1<<28}).stdout.toString().split("\0")].filter(path=>path!==""&&names.has(basename(path))&&!path.includes("node_modules/"));
const mesh=join(process.env.HOME!,"Library/Application Support/semio/fleet/mesh/mesh.sh");
const local=new Map<string,string>();
for(const path of new Set(listed)){const file=join(worktree!,path);if(!existsSync(file))continue;const bytes=readFileSync(file);if(bytes.length<=1048576)local.set(path,createHash("sha256").update(bytes).digest("hex"));}
const paths=[...local.keys()].sort();
console.error(`coordinator: ${paths.length} manifests`);
const call=(origin:string,batch:string[])=>new Promise<any>(resolve=>{
 const child=spawn(mesh,["call",origin,"read"],{stdio:["pipe","pipe","pipe"]});let text="";
 child.stdout.setEncoding("utf8");child.stdout.on("data",chunk=>text+=chunk);child.on("close",()=>{try{resolve(JSON.parse(text.trim().split("\n").at(-1)!));}catch{resolve({ok:false,text:text.slice(0,200)});}});
 child.stdin.end(JSON.stringify({paths:batch}));setTimeout(()=>child.kill(),400000);
});
const origins=only.length>0?only:Array.from({length:22},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`);
writeFileSync(out!,"");
async function sweep(origin:string){
 let queue=[...paths],differ=0,seen=0,failed=0;
 while(queue.length>0){
  const batch=queue.splice(0,200),answer=await call(origin,batch);
  if(answer?.ok!==true){failed++;if(failed>=3){appendFileSync(out!,`${JSON.stringify({origin,error:answer?.reason??answer?.text??"no answer"})}\n`);return;}queue.unshift(...batch);continue;}
  const rows=answer.result.rows as {path:string;sha256?:string}[],got=new Set(rows.map(row=>row.path));
  for(const row of rows){seen++;if(row.sha256!==local.get(row.path)){differ++;appendFileSync(out!,`${JSON.stringify({origin,path:row.path,worker:row.sha256??null,coordinator:local.get(row.path)})}\n`);}}
  for(const path of answer.result.rest??[])queue.push(path);
  for(const path of batch)if(!got.has(path)&&!(answer.result.rest??[]).includes(path)){appendFileSync(out!,`${JSON.stringify({origin,path,worker:null,coordinator:local.get(path),absent:true})}\n`);}
 }
 console.error(`${origin}: read ${seen}, differ ${differ}`);
}
const running=new Set<Promise<void>>();
for(const origin of origins){const task=sweep(origin).finally(()=>running.delete(task));running.add(task);if(running.size>=3)await Promise.race(running);}
await Promise.all(running);
