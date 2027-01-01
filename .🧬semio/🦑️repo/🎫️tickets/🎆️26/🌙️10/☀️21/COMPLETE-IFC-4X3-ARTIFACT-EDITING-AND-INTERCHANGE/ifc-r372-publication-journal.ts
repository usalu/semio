/** 🛡️ Fixed, source-bound recovery metadata and exclusive repo-run ownership for R372. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {closeSync,fsyncSync,linkSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,realpathSync,renameSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),journal=join(generated,"r372-publication-journal"),lock=join(generated,"r372-publisher.lock");
const runs=resolve(".cache/f/runs"),hex=/^[a-f0-9]{64}$/u,runId=/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
type Entry={file:string;before:string;after:string;bytes:number};
type Meta={version:1;checkout:string;priorPin:string;nextPin:string;planPin:string;qualification:string;registry:string;publisher:string;pagesPin:string;files:Entry[]};
const present=(path:string)=>lstatSync(path,{throwIfNoEntry:false});
function regular(path:string):Buffer{const stat=present(path);assert.ok(stat?.isFile()&&!stat.isSymbolicLink()&&path.length<=256,path);return readFileSync(path);}
function durable(path:string,text:string|Buffer){const fd=openSync(path,"wx",0o600);try{writeFileSync(fd,text);fsyncSync(fd);}finally{closeSync(fd);}}
function run(id:string){assert.match(id,runId);const value=JSON.parse(regular(join(runs,id,"run.json")).toString("utf8"));assert.equal(value.id,id);return value;}
function gateRun(id:string,mode?:"--apply"|"--resume"){const value=run(id);assert.ok(typeof value.command==="string"&&value.command.includes("ifc-r372-qualify-publish")&&(!mode||value.command.includes(mode)));return value;}
function terminal(id:string){const value=gateRun(id);assert.ok(["finished","failed","cancelled"].includes(value.state),"Previous publisher remains active");}
export function currentR372Publisher(mode:"--apply"|"--resume"):string{
 const id=process.env.SEMIO_RUN_ID??"";assert.match(id,runId);
 assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,id));
 assert.equal(gateRun(id,mode).state,"running");
 return id;
}

/** 🔐 An atomic owned lock rejects concurrent publishers and reclaims only stopped repo runs. */
export function claimR372Publisher(id:string):()=>void{
 assert.equal(realpathSync(generated),generated);
 assert.equal(gateRun(id).state,"running");
 const candidate=join(generated,"r372-lock-"+id),bytes=Buffer.from(JSON.stringify({version:1,run:id})+"\n");
 durable(candidate,bytes);
 try{
  for(;;){
   try{linkSync(candidate,lock);break;}catch(error){
    if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
    const prior=regular(lock),value=JSON.parse(prior.toString("utf8"));assert.equal(value.version,1);assert.deepEqual(Object.keys(value).sort(),["run","version"]);assert.match(value.run,runId);
    assert.deepEqual(prior,Buffer.from(JSON.stringify(value)+"\n"));terminal(value.run);assert.deepEqual(regular(lock),prior);unlinkSync(lock);
   }
  }
 }finally{unlinkSync(candidate);}
 return ()=>{if(present(lock)&&regular(lock).equals(bytes))unlinkSync(lock);};
}

/** 📦 Saves both source states and a pinned Pages journal before any live mutation. */
export async function prepareR372Journal(input:{checkout:string;priorPin:string;nextPin:string;planPin:string;qualification:string;registry:string;publisher:string;files:Entry[];base:ReadonlyMap<string,string>;updates:ReadonlyMap<string,string>;journalPath?:string}){
 const target=resolve(input.journalPath??journal);assert.ok(target.startsWith(generated+sep));
 assert.equal(realpathSync(generated),generated);assert.ok(!present(target),"Existing publication journal requires recovery");
 for(const value of [input.priorPin,input.nextPin,input.planPin,input.registry])assert.match(value,hex);
 assert.match(input.qualification,runId);assert.match(input.publisher,runId);
 const temp=mkdtempSync(join(generated,"r372-preparing-"));
 try{
  for(const [i,row] of input.files.entries()){
   const path=resolve(row.file),before=input.base.get(path),after=input.updates.get(path);assert.ok(before!==undefined&&after!==undefined);
   assert.equal(digest(before),row.before);assert.equal(digest(after),row.after);assert.equal(Buffer.byteLength(after),row.bytes);
   durable(join(temp,i+"-before"),before);durable(join(temp,i+"-after"),after);
  }
  const pages=await preparePagesJournal({checkout:input.checkout,candidate:resolve(generated,"r372-auth"),journal:join(temp,"pages"),priorPin:input.priorPin,nextPin:input.nextPin});
  const metadata:Meta={version:1,checkout:resolve(input.checkout),priorPin:input.priorPin,nextPin:input.nextPin,planPin:input.planPin,qualification:input.qualification,registry:input.registry,publisher:input.publisher,pagesPin:pages.pin,files:input.files};
  const bytes=Buffer.from(JSON.stringify(metadata)+"\n");durable(join(temp,"ready.json"),bytes);
  assert.ok(!present(target));renameSync(temp,target);
  return {pin:digest(bytes),publisher:input.publisher};
 }finally{if(present(temp))rmSync(temp,{recursive:true,force:true});}
}

/** 🔎 Reopens only a matching authenticated plan, saved bytes and stopped prior publisher. */
export async function openR372Journal(input:{checkout:string;priorPin:string;nextPin:string;planPin:string;qualification:string;registry:string;pin:string;current:string;journalPath?:string}){
 const targetJournal=resolve(input.journalPath??journal);assert.ok(targetJournal.startsWith(generated+sep));
 assert.match(input.pin,hex);assert.equal(realpathSync(generated),generated);assert.ok(present(targetJournal)?.isDirectory()&&!present(targetJournal)?.isSymbolicLink());assert.equal(realpathSync(targetJournal),targetJournal);
 const ready=regular(join(targetJournal,"ready.json"));assert.equal(digest(ready),input.pin);
 const meta=JSON.parse(ready.toString("utf8")) as Meta;
 assert.deepEqual(Object.keys(meta).sort(),["checkout","files","nextPin","pagesPin","planPin","priorPin","publisher","qualification","registry","version"]);
 assert.equal(meta.version,1);assert.equal(meta.checkout,resolve(input.checkout));assert.equal(meta.priorPin,input.priorPin);assert.equal(meta.nextPin,input.nextPin);
 assert.equal(meta.planPin,input.planPin);assert.equal(meta.qualification,input.qualification);assert.equal(meta.registry,input.registry);
 assert.match(meta.publisher,runId);assert.match(meta.pagesPin,hex);assert.ok(meta.files.length===2);
 if(meta.publisher!==input.current){
  terminal(meta.publisher);
  const plain=Bun.file(join(runs,meta.publisher,"output.log")),zip=Bun.file(join(runs,meta.publisher,"output.log.gz"));
  const logged=await plain.exists()?await plain.text():Buffer.from(Bun.gunzipSync(await zip.bytes())).toString("utf8");
  const marker=JSON.stringify({journalPrepared:true,journalPin:input.pin,qualification:input.qualification,registry:input.registry});
  assert.ok(logged.split("\n").includes(marker),"Original publisher did not record this exact recovery authority");
 }
 const plan={version:1,scope:"ifc-standalone-pn-and-quarter-turn",files:meta.files};
 assert.equal(digest(JSON.stringify(plan,null,2)+"\n"),input.planPin);
 const saved=meta.files.map((entry,i)=>{
  const before=regular(join(targetJournal,i+"-before")),after=regular(join(targetJournal,i+"-after"));
  assert.equal(digest(before),entry.before);assert.equal(digest(after),entry.after);assert.equal(after.length,entry.bytes);
  const target=resolve(entry.file),live=readR372Ordinary(target);assert.ok(live!==undefined&&(digest(live)===entry.before||digest(live)===entry.after));
  return {entry,target,before,after,live};
 });
 const old=new Map(saved.map(row=>[row.target,row.before.toString("utf8")]));
 assert.ok(captureR372Predecessor(path=>old.get(path)??readR372Ordinary(path)),"Unrelated predecessor source changed");
 const pagePath=join(targetJournal,"pages"),pageReady=regular(join(pagePath,"ready.json"));
 assert.equal(digest(pageReady),meta.pagesPin);
 assert.deepEqual(JSON.parse(pageReady.toString("utf8")),{version:1,checkout:meta.checkout,priorPin:meta.priorPin,nextPin:meta.nextPin});
 assert.equal((await readPinnedStandaloneIfcSite(join(pagePath,"prior"),meta.priorPin)).size,10);
 assert.equal((await readPinnedStandaloneIfcSite(join(pagePath,"next"),meta.nextPin)).size,10);
 return {meta,saved,pages:{checkout:meta.checkout,journal:pagePath,pin:meta.pagesPin}};
}
