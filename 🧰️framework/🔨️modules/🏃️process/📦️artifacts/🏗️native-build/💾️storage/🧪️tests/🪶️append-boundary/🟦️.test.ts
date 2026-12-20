import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { loadProductFunctionsSyncV1 } from "../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import * as journal from "../../📜️journal/🟦️.ts";
import corpus from "./🔣️.json";
import schema from "./🧬️schema.json";

test("the native journal reports possible mutation only after accepting the reservation",async()=>{
 expect(new Ajv().compile(schema)(corpus)).toBe(true);
 const db=new Database(":memory:");
 try{
  for(const row of corpus){
   const facts=db.query("select ?1 <= ?2 as mutation, ?1 <= ?2 and not ?3 as success").get(row.bytes,row.capacity,+row.writeFailure) as {mutation:number;success:number};
   expect(row.mutation).toBe(Boolean(facts.mutation));
   const observed:string[]=[],progress:string[]=[],failure=new Error("write failed"),root="/memory";
   const control={signal:new AbortController().signal,remainingMilliseconds:()=>2000};
   let bytes="",held=false;
   const storage=loadProductFunctionsSyncV1(new URL("../../🟦️.ts",import.meta.url),["storageCustodyV1"],{
    ...journal,schema:journal.nativeStorageSchemaV1,admit:journal.readNativeStorageDataV1,
    checkResourceLeaseControl:()=>{}, requireMaterializedPathV1:(path:string)=>path, resolve:(path:string)=>path,
    join:(...parts:string[])=>parts.join("/"), createJournalReceiptV1:()=>({}),
    requireNoNestedNativeJournalV1:()=>{}, withNativeJournalWriterScopeV1:(_directory:string,_resource:string,body:()=>unknown)=>body(),
    acquireQueuedResourceLease:async()=>{held=true;return{release:()=>{held=false;}};}, randomBytes:()=>({toString:()=>"memory"}),
    nativeJournalProgressV1:()=> (phase:string)=>{progress.push(phase);},
    readHealedCleanupJournalV1:async()=>({state:journal.nativeStorageStateV1(),text:"",healed:false}),
    constants:{O_WRONLY:1,O_APPEND:2,O_CREAT:4,O_NOFOLLOW:8},
    openSync:()=>{expect(held).toBe(true);expect(observed).toEqual(["append"]);return 1;},
    withNativeJournalDescriptorV1:(_fd:number,body:()=>unknown)=>body(),
    fstatSync:()=>({isFile:()=>true,nlink:1,size:Buffer.byteLength(bytes)}),
    appendFileSync:(_fd:number,text:string)=>{bytes+=text;if(row.writeFailure)throw failure;},
    fsyncSync:()=>{},
   }).storageCustodyV1;
   let syncs=0;
   const port={observe:async()=>({root,identity:"memory",maximumPhysicalBytes:row.capacity}),recheck:async()=>{},withJournal:async(_control:unknown,body:(control:unknown)=>unknown)=>body(control),syncMetadata:async()=>{expect(held).toBe(true);syncs++;}};
   const custody=await storage({control,port,policy:{version:1,root,leaseDirectory:"/leases",capacityBytes:row.capacity,maximumWorkspaceBytes:row.capacity,maximumArtifactBytes:row.capacity}});
   const event={type:"reserved",allocation:{id:"a".repeat(32),owner:"memory",kind:"artifact-publication",bytes:row.bytes,phase:"reserved"}} as const;
   const work=custody.transaction(control,(_state:unknown,append:(event:journal.NativeStorageEventV1,observe:(phase:string)=>void)=>void)=>append(event,phase=>observed.push(phase)));
   if(facts.success)await expect(work).resolves.toBeUndefined();
   else await expect(work).rejects.toThrow(row.writeFailure?failure.message:"Native storage capacity exhausted");
   expect(observed).toEqual(row.mutation?["append"]:[]);
   expect(progress.includes("append-project")).toBe(true);
   expect(progress.includes("append-fsync")).toBe(Boolean(facts.success));
   expect(syncs).toBe(Number(row.mutation));
   expect(held).toBe(false);
  }
 }finally{db.close();}
});
