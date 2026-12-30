import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import fixture from "./browser-site-observer-cases.json" with { type:"json" };
import { checkEvidence, parseLog, truncatedCommand, verifyInventory } from "./browser-site-observer.mjs";

const id="20261228T033840013Z-48170-3w0ic9",site="/work/site",cwd="/work";
const snapshot = "b".repeat(64);
const inner=["repo","dev","browser-site","trinity-jack","release","--component-source="+snapshot,"--site-output="+site];
const outer=["repo","capacity","run","--memory=4096","--cpu=1","--language=en","--",...inner];
const start="Run "+id+": output and log are kept on this machine in /runs/"+id;
const finish="Run "+id+" ended with exit code 0: output and log in /runs/"+id;
const published="Static site 1234567890abcdef: 1 files, 5 bytes in "+site;
const baseline=()=>{
 const parts=parseLog([start,published,finish].join("\n"));
 return {site,memoryMiB:4096,sourceSnapshotDigest:snapshot,expectedSourceSnapshotDigest:snapshot,innerArgv:[...inner],outerArgv:[...outer],cwd,expectedRoot:cwd,terminalWritten:true,launchedAt:10,observedAt:12,exitCode:0,signal:null,interrupted:false,...parts,record:{id,state:"finished",exitCode:0,startedAtMs:10,finishedAtMs:11,command:truncatedCommand(outer.slice(1))},manifest:{site:"1234567890abcdef",files:[{path:"index.html",bytes:5}],bytes:5},manifestBefore:"same",manifestAfter:"same",inventoryVerified:true};
};
function mutate(e:any,kind:string){
 switch(kind){
  case "valid":break;
  case "snapshot":e.sourceSnapshotDigest="c".repeat(64);break;
  case "snapshot-short":e.sourceSnapshotDigest=e.expectedSourceSnapshotDigest=snapshot.slice(0,12);break;
  case "nested":case "nested-missing":case "nested-duplicate":{
   const n="20261228T033840013Z-48171-3w0ic9",ns=start.replace(id,n),ne=finish.replace(id,n);
   const lines=kind==="nested"?[start,ns,ne,published,finish]:kind==="nested-missing"?[start,ns,published,finish]:[start,ns,ne,ne,published,finish];
   Object.assign(e,parseLog(lines.join("\n")));break;
  }
  case "inner":e.innerArgv[6]="--site-output=/else";break;
  case "argv-snapshot":e.innerArgv[5]="--component-source="+"c".repeat(64);break;
  case "argv-missing":e.innerArgv.splice(5,1);break;
  case "argv-duplicate":e.innerArgv.push(e.innerArgv[5]);break;
  case "outer":e.outerArgv[3]="--memory=1";break;
  case "cwd":e.cwd="/else";break;
  case "terminal":e.terminalWritten=false;break;
  case "exit":e.exitCode=1;break;
  case "signal":e.signal="SIGTERM";break;
  case "interrupted":e.interrupted=true;break;
  case "start":Object.assign(e,parseLog([published,finish].join("\n")));break;
  case "duplicate":Object.assign(e,parseLog([start,start,published,finish].join("\n")));break;
  case "id":Object.assign(e,parseLog([start,published,finish.replace(id,"20261228T033840013Z-48171-3w0ic9")].join("\n")));break;
  case "end":Object.assign(e,parseLog([start,published,finish.replace("code 0","code 1")].join("\n")));break;
  case "record":e.record.state="failed";break;
  case "time":e.record.finishedAtMs=13;break;
  case "command":e.record.command+=" --unexpected";break;
  case "publication":Object.assign(e,parseLog([start,finish].join("\n")));break;
  case "site":e.manifest.site="fedcba0987654321";break;
  case "count":e.manifest.files=[];break;
  case "bytes":e.manifest.bytes=6;break;
  case "out":e.publications[0].out="/else";break;
  case "manifest":e.manifestAfter="different";break;
  case "inventory":e.inventoryVerified=false;break;
  default:throw Error(kind);
 }
}
test("neutral cases agree with SQLite and the observer policy",()=>{
 const db=new Database(":memory:");
 try {
  for(const row of fixture.cases){
   const e=baseline();mutate(e,row.kind);
   const p=e.publications[0],end=e.ends.find((x:any)=>x.id===e.starts[0]);
   const pair=db.query("with s as (select value id from json_each(?)), e as (select json_extract(value, '$.id') id from json_each(?)) select (select count(*) from s)>0 and (select count(*) from s)=(select count(*) from e) and (select count(distinct id) from s)=(select count(*) from s) and (select count(distinct id) from e)=(select count(*) from e) and not exists(select 1 from s where (select count(*) from e where e.id=s.id)<>1) as paired").get(JSON.stringify(e.starts),JSON.stringify(e.ends)) as {paired:number};
   const sql=db.query("select ? = ? and ? = ? and ? = ? and ? = 1 and ? = 0 and ? is null and ? = 0 and ? = 1 and ? = ? and ? = 0 and ? = ? and ? = 'finished' and ? = 0 and ? = ? and ? = 1 and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = 1 and ? >= ? - 1000 and ? <= ? as accepted");
   const value=sql.get(JSON.stringify(e.innerArgv),JSON.stringify(inner),JSON.stringify(e.outerArgv),JSON.stringify(outer),e.cwd,cwd,+e.terminalWritten,e.exitCode,e.signal,+e.interrupted,pair.paired,e.starts[0]??"",end?.id??"",end?.code??-1,e.record.id,e.starts[0]??"",e.record.state,e.record.exitCode,e.record.command,truncatedCommand(outer.slice(1)),e.publications.length,p?.site??"",e.manifest.site,p?.files??-1,e.manifest.files.length,p?.bytes??-1,e.manifest.bytes,p?.out??"",site,e.manifestBefore,e.manifestAfter,+e.inventoryVerified,e.record.startedAtMs,e.launchedAt,e.record.finishedAtMs,e.observedAt) as {accepted:number};
   const snapshotCheck = db.query("select length(?1) = 64 and ?1 not glob '*[^0-9a-f]*' and ?1 = ?2 as accepted")
     .get(e.sourceSnapshotDigest, e.expectedSourceSnapshotDigest) as { accepted: number };
   expect(Boolean(value.accepted && snapshotCheck.accepted)).toBe(row.allowed);
   let accepted=true;try{checkEvidence(e);}catch{accepted=false;}expect(accepted).toBe(row.allowed);
  }
 }finally{db.close();}
});
test("inventory verification rejects content drift and unlisted files",async()=>{
 const folder=await mkdtemp(join(import.meta.dir,"🗑️generated","observer-fixture-"));
 try{
  const bytes=Buffer.from("hello"),sha=createHash("sha256").update(bytes).digest("hex");
  await writeFile(join(folder,"index.html"),bytes);
  await writeFile(join(folder,"semio-site.json"),JSON.stringify({version:1,site:"1234567890abcdef",bytes:5,files:[{path:"index.html",bytes:5,sha256:sha}]}));
  const result=await verifyInventory(folder);expect(result.manifest.site).toBe("1234567890abcdef");
  await writeFile(join(folder,"index.html"),"wrong");await expect(verifyInventory(folder)).rejects.toThrow();
  await writeFile(join(folder,"index.html"),bytes);await writeFile(join(folder,"extra"),"x");await expect(verifyInventory(folder)).rejects.toThrow();
 }finally{await rm(folder,{recursive:true,force:true});}
});

test("publication parser follows the exact current English catalog",()=>{
 const result=parseLog(published);expect(result.publications).toEqual([{site:"1234567890abcdef",files:1,bytes:5,out:site}]);
 expect(parseLog("Published site 1234567890abcdef to "+site+": 1 files, 5 bytes").publications).toEqual([]);
 expect(parseLog("Local site trinity-jack: "+site).publications).toEqual([]);
 expect(parseLog(published+"\n"+published).publications).toHaveLength(2);
});
