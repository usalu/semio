import {createHash,randomInt} from "node:crypto";
import {execFileSync} from "node:child_process";
import {mkdir,open,readFile,readdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {lostKeepV1,lostLocationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts";

type Row={path:string;loserSha256:string;loserBytes:number;retrievable:boolean};
const root=process.cwd(),lost=resolve(root,".cache/f/lost"),store="/Volumes/semio-store/v1/blobs",hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const rows=JSON.parse(execFileSync("repo",["replica","conflicts","--loser","g1-m18","--json"],{encoding:"utf8",maxBuffer:10_000_000})) as Row[];
const wanted=new Map<string,Row>();for(const row of rows)if(row.retrievable&&!wanted.has(row.loserSha256))wanted.set(row.loserSha256,row);
const known=new Map<string,string>();
for(const entry of await readdir(lost,{withFileTypes:true})){
 if(!entry.isDirectory())continue;
 const directory=join(lost,entry.name);
 try{const item=JSON.parse(await readFile(join(directory,".lost.json"),"utf8")) as {sha256:string;name:string;bytes:number};if(!wanted.has(item.sha256))continue;const file=join(directory,item.name),bytes=await readFile(file);if(bytes.length===item.bytes&&hash(bytes)===item.sha256)known.set(item.sha256,file);}catch{}
}
const handles:Awaited<ReturnType<typeof open>>[]=[],failures:string[]=[],created=new Map<string,string>();
try{
 for(const [sha,row] of wanted){
  if(known.has(sha))continue;
  try{
   const source=join(store,sha.slice(0,2),sha),bytes=await readFile(source);
   if(bytes.length!==row.loserBytes||hash(bytes)!==sha)throw Error("source digest mismatch");
   let hlc:string,directory:string;
   for(;;){hlc=`${Date.now()}-${String(randomInt(1_000_000)).padStart(6,"0")}-g1-m18`;directory=join(lost,lostLocationV1(hlc,row.path).folder);try{await mkdir(directory);break;}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}}
   handles.push(await open(directory,"r"));
   const file=await lostKeepV1(lost,hlc,row.path,"g1-m18",{file:source}),copy=await readFile(file);
   if(copy.length!==row.loserBytes||hash(copy)!==sha)throw Error("copy digest mismatch");
   known.set(sha,file);created.set(sha,file);
  }catch(error){failures.push(`${sha}: ${String(error)}`);}
  if((created.size+failures.length)%50===0)console.log(`Backed up ${created.size}; failed ${failures.length}; already preserved ${known.size-created.size}`);
 }
 const lines=["# Local Conflict Backup","",`Listed ${rows.length} conflict rows with ${wanted.size} distinct retrievable digests. Independently verified ${known.size} local copies: ${created.size} created in this pass and ${known.size-created.size} already present. Failures: ${failures.length}. Copies are in the replica lost area and remain subject to the recovery guard; this does not prove semantic reconciliation.`,"","| Path | Digest | Local copy |","| --- | --- | --- |"];
 for(const row of rows)if(row.retrievable)lines.push(`| \`${row.path}\` | \`${row.loserSha256}\` | \`${known.get(row.loserSha256)??"unavailable"}\` |`);
 if(failures.length)lines.push("","Failures:",...failures.map(x=>`- ${x}`));
 await writeFile(resolve(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS/📝️conflict-local-backup.md"),lines.join("\n")+"\n");
 console.log(`Backup complete: ${known.size}/${wanted.size} verified; ${failures.length} failures; holding new directories for the guard refresh`);
 await new Promise(resolve=>setTimeout(resolve,35_000));
 if(failures.length)process.exitCode=1;
}finally{for(const handle of handles)await handle.close().catch(()=>{});}
