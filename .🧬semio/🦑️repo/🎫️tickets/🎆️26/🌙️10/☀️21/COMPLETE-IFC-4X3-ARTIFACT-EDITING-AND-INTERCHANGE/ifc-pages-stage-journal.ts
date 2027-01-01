/** 📦 Recovers an interrupted single-owner standalone Pages publication. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,open,readFile,realpath,rename,unlink} from "node:fs/promises";
import {join,resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const manifest=".ifc-poc.json",record="ready.json";
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
type Authority=Readonly<{checkout:string;journal:string;pin:string}>;
type Plan=Readonly<{version:1;checkout:string;priorPin:string;nextPin:string}>;
type Preparation=Omit<Authority,"pin">&Omit<Plan,"version"|"checkout">&{candidate:string};
type Step={phase:"asset"|"manifest"|"retire";path:string};
type Files=ReadonlyMap<string,Buffer>;
const missing=(error:unknown)=>(error as NodeJS.ErrnoException).code==="ENOENT";

async function directory(path:string):Promise<string>{
 const absolute=resolve(path);
 assert.equal(await realpath(absolute),absolute);
 assert.ok((await lstat(absolute)).isDirectory());
 return absolute;
}

async function present(path:string):Promise<Buffer|undefined>{
 try{
  assert.ok(path.length<=256&&(await lstat(path)).isFile(),"Expected a regular publication file "+path);
  return await readFile(path);
 }catch(error){if(!missing(error))throw error;}
}

async function durableCreate(path:string,bytes:Uint8Array):Promise<void>{
 assert.ok(path.length<=256);
 const handle=await open(path,"wx");
 try{await handle.writeFile(bytes);await handle.sync();}finally{await handle.close();}
}

async function snapshot(path:string,pin:string):Promise<Map<string,Buffer>>{
 const files=await readPinnedStandaloneIfcSite(path,pin);
 const receipt=await present(join(path,manifest));
 assert.ok(receipt&&digest(receipt)===pin,"Publication manifest changed");
 return new Map([...files,[manifest,receipt]]);
}

async function save(directory:string,files:Files):Promise<void>{
 await mkdir(directory);
 for(const [name,bytes] of files)await durableCreate(join(directory,name),bytes);
}

/** 📝 Captures independently verified old and new bytes before any live file can change. */
export async function preparePagesJournal(input:Preparation):Promise<Authority>{
 const checkout=await directory(input.checkout),candidate=await directory(input.candidate),journal=resolve(input.journal);
 assert.notEqual(checkout,candidate);
 assert.notEqual(input.priorPin,input.nextPin);
 const prior=await snapshot(checkout,input.priorPin),next=await snapshot(candidate,input.nextPin);
 assert.ok((await lstat(join(checkout,".git"))).isDirectory());
 const plan:Plan={version:1,checkout,priorPin:input.priorPin,nextPin:input.nextPin};
 const bytes=Buffer.from(JSON.stringify(plan)+"\n");
 await mkdir(journal);
 await save(join(journal,"prior"),prior);
 await save(join(journal,"next"),next);
 await durableCreate(join(journal,record),bytes);
 return Object.freeze({checkout,journal,pin:digest(bytes)});
}

const equals=(a:Buffer|undefined,b:Buffer|undefined)=>a===undefined?b===undefined:b!==undefined&&a.equals(b);
const prefix=(file:Buffer,known:Buffer|undefined)=>known!==undefined&&file.length<=known.length&&file.equals(known.subarray(0,file.length));

/** 🔄 Finishes or reverses a pinned journal under the single Pages publisher. */
export async function resumePagesJournal(scope:Authority,wanted:string,onStep?:(step:Step)=>void|Promise<void>){
 const checkout=await directory(scope.checkout),journal=await directory(scope.journal);
 const ready=await present(join(journal,record));
 assert.ok(ready&&digest(ready)===scope.pin,"Publication journal authentication failed");
 const plan=JSON.parse(ready.toString("utf8")) as Plan;
 assert.equal(plan.version,1);assert.equal(plan.checkout,checkout);
 assert.ok(wanted===plan.priorPin||wanted===plan.nextPin,"Publication journal requested pin");
 const [prior,next]=await Promise.all([snapshot(join(journal,"prior"),plan.priorPin),snapshot(join(journal,"next"),plan.nextPin)]);
 const desired=wanted===plan.nextPin?next:prior;
 const names=[...new Set([...prior.keys(),...next.keys()])].sort();
 const rows=names.map((name,index)=>({name,live:join(checkout,name),scratch:join(checkout,".ifc-pub-"+scope.pin.slice(0,12)+"-"+index),
  prior:prior.get(name),next:next.get(name),wanted:desired.get(name)}));
 type Row=(typeof rows)[number];
 const known=async(row:Row)=>{
  const live=await present(row.live),scratch=await present(row.scratch);
  assert.ok(equals(live,row.prior)||equals(live,row.next),"Publication found unowned live bytes "+row.name);
  assert.ok(!scratch||prefix(scratch,row.prior)||prefix(scratch,row.next),"Publication found unowned temporary bytes "+row.name);
  return {live,scratch};
 };
 for(const row of rows)await known(row);
 let changed=0;
 const commit=async(row:Row,phase:Step["phase"])=>{
  const {live,scratch}=await known(row);
  if(scratch)await unlink(row.scratch);
  if(equals(live,row.wanted))return;
  if(row.wanted){
   await durableCreate(row.scratch,row.wanted);
   assert.ok(equals(await present(row.live),live),"Publication live file changed before rename "+row.name);
   await rename(row.scratch,row.live);
  }else await unlink(row.live);
  changed++;
  await onStep?.({phase,path:row.name});
 };
 for(const row of rows)if(row.wanted&&row.name!==manifest&&row.name!=="index.html")await commit(row,"asset");
 await commit(rows.find(row=>row.name==="index.html")!,"asset");
 await commit(rows.find(row=>row.name===manifest)!,"manifest");
 for(const row of rows)if(!row.wanted)await commit(row,"retire");
 for(const row of rows){
  const {live,scratch}=await known(row);
  assert.ok(equals(live,row.wanted)&&!scratch,"Publication did not converge "+row.name);
 }
 return {checkout,pin:wanted,assets:(await readPinnedStandaloneIfcSite(checkout,wanted)).size,changed};
}
