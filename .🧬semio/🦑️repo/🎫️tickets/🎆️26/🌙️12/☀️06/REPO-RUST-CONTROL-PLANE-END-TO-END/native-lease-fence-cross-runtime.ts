import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync } from "node:fs";
import { dirname,join } from "node:path";
import { acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,type ResourceLeaseControl } from __LEASE_IMPORT__;
import { applyResourceLeaseNamespaceFenceV1,requireResourceLeaseNamespaceOpenV1,type ResourceLeaseNamespaceFenceRequestV1 } from __FENCE_IMPORT__;

const [native,base,custody]=process.argv.slice(2) as [string,string,string|undefined];
const fixturePath=__FIXTURE__;
const fixture=JSON.parse(readFileSync(fixturePath,"utf8")) as {id:string;state:string;result:string}[];
const schema=JSON.parse(readFileSync(join(dirname(fixturePath),"../🧬️schema/🔣️.json"),"utf8"));
const validation=new Ajv({strict:false});
assert.equal(validation.validate({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/AdmissionFixture"},fixture),true);
const control:ResourceLeaseControl={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>Promise.resolve()};
function namespace(id:string){const directory=join(base,id,"c"),partition=join(base,id,"l");mkdirSync(directory,{recursive:true});mkdirSync(join(partition,"m","data"),{recursive:true});return {directory,partition};}
async function withWriter<T>(binding:ReturnType<typeof namespace>,body:(proof:ReturnType<typeof captureResourceLeaseWriterProofV1>)=>T):Promise<T>{
 const resource="native-fixed-image:"+binding.partition;
 const lease=await acquireResourceLease({directory:binding.directory,resource,mode:"exclusive",timeoutMs:1000,signal:control.signal,control});
 try{return await body(captureResourceLeaseWriterProofV1(lease,binding.directory,resource,control));}finally{lease.release();}
}
const transition="a".repeat(32);
const close:ResourceLeaseNamespaceFenceRequestV1={version:1,kind:"begin",expectedRevision:0,transition};
const reopen:ResourceLeaseNamespaceFenceRequestV1={version:1,kind:"reopen",expectedRevision:1,transition};
const run=(binding:ReturnType<typeof namespace>)=>{
 const result=Bun.spawnSync([native,binding.directory,binding.partition]);
 assert.equal(result.exitCode,0,result.stderr.toString());
 return result.stdout.toString().trim();
};
function typeScript(binding:ReturnType<typeof namespace>){
 try{requireResourceLeaseNamespaceOpenV1(binding);return "open";}catch(error){
  if(!(error instanceof Error))throw error;
  if(error.message.includes("pending"))return "pending";
  if(error.message.includes("original lease namespace generation"))return "changed";
  if(error.message.includes("durable lease namespace record"))return "invalid";
  throw error;
 }
}
using db=new Database(":memory:");
const oracle=db.query<{value:string},[string]>(`select CASE WHEN ?1 IN ('pending','staged') THEN 'pending'
 WHEN ?1='changed' THEN 'changed' WHEN ?1='malformed' THEN 'invalid' ELSE 'open' END as value`);
for(const [index,row] of fixture.entries()){
 const binding=namespace(String(index));
 if(row.state!=="absent"&&row.state!=="staged")await withWriter(binding,proof=>{
  applyResourceLeaseNamespaceFenceV1(binding,close,proof,control);
  if(row.state!=="pending")applyResourceLeaseNamespaceFenceV1(binding,reopen,proof,control);
 });
 if(row.state==="changed"){
  const data=join(binding.partition,"m","data");
  renameSync(data,data+"-original");mkdirSync(data);
 }
 if(row.state==="malformed"){
  const record=readdirSync(binding.directory).find(name=>name.startsWith("lease-fence-")&&name.endsWith(".json"))!;
  writeFileSync(join(binding.directory,record),"{");
 }
 if(row.state==="staged"){
  const hash=new Bun.CryptoHasher("sha256").update(binding.partition).digest("hex");
  writeFileSync(join(binding.directory,"lease-fence-"+hash+".json.next"),"{");
 }
 assert.equal(oracle.get(row.state)?.value,row.result,row.id);
 assert.equal(typeScript(binding),row.result,row.id);
 assert.equal(run(binding),row.result,row.id);
 console.log(row.id+": "+row.result);
}

const binding=namespace("race");
await withWriter(binding,()=>undefined);
const reader=Bun.spawn([native,binding.directory,binding.partition,"race"],{stdout:"pipe",stderr:"pipe",stdin:"pipe"});
try{
 const stdout=reader.stdout.getReader();
 const ready=await stdout.read();
 assert.equal(new TextDecoder().decode(ready.value).trim(),"ready");
 await withWriter(binding,proof=>applyResourceLeaseNamespaceFenceV1(binding,close,proof,control));
 reader.stdin.write("go\n");
 reader.stdin.end();
 let output="";
 for(;;){const chunk=await stdout.read();if(chunk.done)break;output+=new TextDecoder().decode(chunk.value);}
 assert.equal(await reader.exited,0,await new Response(reader.stderr).text());
 assert.equal(output.trim(),"pending");
 await withWriter(binding,proof=>applyResourceLeaseNamespaceFenceV1(binding,reopen,proof,control));
 assert.equal(run(binding),"open");
 console.log("native precheck open, TypeScript closes, native rejects under actual shared guard, original generation reopens");
}finally{
 if(reader.exitCode===null){reader.kill();await reader.exited;}
}
 
if(custody){
 const scope=namespace("route");
 const resource="native-fixed-image:"+scope.partition;
 const initial=await acquireQueuedResourceLease({directory:scope.directory,resource,mode:"shared",owner:"fixture-native-route",timeoutMs:1000,signal:control.signal});
 initial.release();
 const process=Bun.spawn([custody,scope.directory,scope.partition,"race"],{stdout:"pipe",stderr:"pipe",stdin:"pipe"});
 try{
  const stdout=process.stdout.getReader();
  const ready=await stdout.read();
  assert.equal(new TextDecoder().decode(ready.value).trim(),"ready");
  await withWriter(scope,proof=>applyResourceLeaseNamespaceFenceV1(scope,close,proof,control));
  process.stdin.write("go\n");
  process.stdin.end();
  let output="";
  for(;;){const chunk=await stdout.read();if(chunk.done)break;output+=new TextDecoder().decode(chunk.value);}
  assert.equal(await process.exited,0,await new Response(process.stderr).text());
  assert.equal(output.trim(),"pending");
  const pre=Bun.spawnSync([custody,scope.directory,scope.partition,"pre"]);
  assert.equal(pre.exitCode,0,pre.stderr.toString());
  assert.equal(pre.stdout.toString().trim(),"pending");
  const guardQueue=join(scope.directory,new Bun.CryptoHasher("sha256").update(resource).digest("hex")+".queue");
  const entries=lstatSync(guardQueue,{throwIfNoEntry:false})===undefined?[]:readdirSync(guardQueue);
  assert.deepEqual(entries,[]);
  await withWriter(scope,proof=>applyResourceLeaseNamespaceFenceV1(scope,reopen,proof,control));
  assert.equal(run(scope),"open");
  console.log("Repo custody precheck publishes no ticket, raced native custody withdraws its control ticket, same generation reopens");
 }finally{if(process.exitCode===null){process.kill();await process.exited;}}
}

if(custody){
 const documentPath=join(dirname(fixturePath),"graph-document-admission.json");
 const documents=JSON.parse(readFileSync(documentPath,"utf8")) as {id:string;situation:string;outcome:string}[];
 assert.equal(validation.validate({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/GraphDocumentAdmissionFixture"},documents),true);
 const oracle=db.query<{value:string},[string]>(`select CASE WHEN ?='foreign' THEN 'invalid' ELSE 'busy' END as value`);
 for(const [index,row] of documents.entries()){
  const binding=namespace("d"+index),mode="document-"+row.situation;
  assert.equal(oracle.get(row.situation)?.value,row.outcome,row.id);
  if(row.situation==="pre"||row.situation==="foreign"){
   if(row.situation==="pre")await withWriter(binding,proof=>applyResourceLeaseNamespaceFenceV1(binding,close,proof,control));
   else await withWriter(binding,()=>undefined);
   const child=Bun.spawnSync([custody,binding.directory,binding.partition,mode],{timeout:3000});
   assert.equal(child.exitCode,0,child.stderr.toString());
   assert.equal(child.stdout.toString().trim(),row.outcome,row.id);
  }else{
   await withWriter(binding,()=>undefined);
   const child=Bun.spawn([custody,binding.directory,binding.partition,mode],{stdout:"pipe",stderr:"pipe",stdin:"pipe"});
   const stdout=child.stdout.getReader();
   const send=async()=>{
    child.stdin.write("go\n");
    child.stdin.end();
    const timeout=setTimeout(()=>child.kill(),2000);
    try {
     let output="";
     for(;;){const chunk=await stdout.read();if(chunk.done)break;output+=new TextDecoder().decode(chunk.value);}
     const status=await child.exited;
     assert.equal(status,0,await new Response(child.stderr).text());
     assert.equal(output.trim(),row.outcome,row.id);
    }finally{clearTimeout(timeout);}
   };
   try{
    const ready=await stdout.read();
    assert.equal(new TextDecoder().decode(ready.value).trim(),"ready");
    if(row.situation==="race"){
     await withWriter(binding,proof=>applyResourceLeaseNamespaceFenceV1(binding,close,proof,control));
     await send();
     await withWriter(binding,proof=>applyResourceLeaseNamespaceFenceV1(binding,reopen,proof,control));
    }else{
     await withWriter(binding,async()=>await send());
    }
   }finally{if(child.exitCode===null){child.kill();await child.exited;}}
  }
  const names=readdirSync(binding.directory).filter(name=>name.endsWith(".queue"));
  assert.deepEqual(names.flatMap(name=>readdirSync(join(binding.directory,name))),[]);
  console.log("graph document",row.situation,row.outcome);
 }
}
