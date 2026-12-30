/** 🔐️ The host endpoint accepts only the authenticated partition identity and door. */
import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{hostExecutionFingerprintV1}from"../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import{repositoryCommandKernelKeyV1}from"../../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import{ownedPinEnvironmentV1}from"../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupDigestV1,partitionGroupV1,releasePartitionPinV1}from"../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1}from"../../../🏛️sealed/🟦️.ts";
import cases from"./partition.json" with{type:"json"};

test("host partition identities agree with authenticated pins",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"host-pin-")),policy=sealedPolicyV1;
 const install=(name:string)=>{const entry=sealedEntryOfV1(root,name,policy),text="snapshot "+name,loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),pointer={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:2,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));return pointer;};
 const db=new Database(":memory:");let token:string|undefined;
 try{
  const utility=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/🧰️utility/🟦️.ts",import.meta.url))),door=install("door"),kernel=install(utility),held=acquirePartitionGroupV1(root,"door",[utility],partitionGroupV1(door,[kernel]),policy),digest=partitionGroupDigestV1(held.group);token=held.token;
  expect(digest).not.toBe(door.digest);const expected=createHash("sha256").update(JSON.stringify([kernel.entry,kernel.digest,kernel.loader])).digest("hex");
  for(const row of cases){
   const environment=ownedPinEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:row.pin?token:"missing",SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:row.group?digest:"0".repeat(64),SEMIO_SEALED_DOOR_DIGEST:row.door?door.digest:"0".repeat(64)}),implementation=row.implementation?digest:"0".repeat(64);
   const oracle=db.query<{accepted:number},[number,number,number,number]>("SELECT ?1 AND ?2 AND ?3 AND ?4 AS accepted").get(Number(row.pin),Number(row.group),Number(row.door),Number(row.implementation))!;
   expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
   if(row.accepted)expect(hostExecutionFingerprintV1(environment,implementation,root),row.name).toBe(expected);else expect(()=>hostExecutionFingerprintV1(environment,implementation,root),row.name).toThrow(row.error!);
  }
 }finally{if(token)releasePartitionPinV1(root,token,policy);db.close();rmSync(root,{recursive:true,force:true});}
});
