import assert from "node:assert/strict";
import {appendFile,mkdtemp,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {appendClosedJournalEventsV1,appendEventsV1,storePathsV1,type FleetEventV1} from "./🗑️generated/closed-journal.ts";
import {writerLifetimeV1} from "./writer-lifetime.ts";

const {physicalLockBackendV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"));
const origin="g1-scratch";
const event=(counter:number,path:string):FleetEventV1=>({version:1,hlc:"1798350000000-"+String(counter).padStart(6,"0")+"-"+origin,operation:"delete",path,base:null});
const cases=JSON.parse(await readFile(new URL("./journal-closed-tail-cases.json",import.meta.url),"utf8")) as {condition:string;result:string}[];
const scratch=await mkdtemp(resolve(import.meta.dir,"🗑️generated","closed-"));
try{
 for(const {condition,result} of cases){
  const root=join(scratch,condition),first=await appendEventsV1(root,origin,[event(0,"first")]),directory=join(storePathsV1(root).origins,origin);
  const segments=join(directory,"segments"),segment=join(segments,(await readdir(segments))[0]!),headFile=join(directory,"head.json"),lockFile=join(root,"writer.lock");
  const original=await readFile(segment);
  const expected=condition==="changed-head"?{...first,events:2}:first;
  const incoming=condition==="foreign-origin"?{...event(1,"second"),hlc:"1798350000000-000001-g1-foreign"}:event(1,"second");
  if(condition==="unclassified-tail")await appendFile(segment,"unclassified child bytes\n");
  if(condition==="short")await writeFile(segment,original.subarray(0,-1));
  if(condition==="invalid-boundary")await writeFile(segment,Buffer.concat([original.subarray(0,-1),Buffer.from("x")]));
  const before=await readFile(segment),headBefore=await readFile(headFile);
  await writeFile(lockFile,"persistent");
  const physical=physicalLockBackendV1();
  physical.retain(lockFile);
  assert(physical.tryLock("exclusive"));
  const writer=writerLifetimeV1(physical);
  try{
   if(condition==="closed-lease")writer.close();
   if(result==="append"){
    const head=await appendClosedJournalEventsV1(root,origin,[incoming],expected,writer);
    assert.equal(head.events,2);
    assert.equal((await readFile(segment)).toString(),before.toString()+JSON.stringify(incoming)+"\n");
    assert.deepEqual(JSON.parse(await readFile(headFile,"utf8")),head);
   }else{
    await assert.rejects(appendClosedJournalEventsV1(root,origin,[incoming],expected,writer),new RegExp(result));
    assert.deepEqual(await readFile(segment),before);
    assert.deepEqual(await readFile(headFile),headBefore);
   }
   console.log(condition,result);
  }finally{writer.close();}
 }
}finally{await rm(scratch,{recursive:true,force:true});}
