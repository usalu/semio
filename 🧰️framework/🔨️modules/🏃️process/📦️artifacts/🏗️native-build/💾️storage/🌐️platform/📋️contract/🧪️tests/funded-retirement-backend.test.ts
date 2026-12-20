import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import rows from "./funded-retirement-backend.json" with {type:"json"};
import schema from "./funded-retirement-backend.schema.json" with {type:"json"};
import settlementRows from "./funded-settlement.json" with {type:"json"};
import settlementSchema from "./funded-settlement.schema.json" with {type:"json"};

const source=ts.createSourceFile("platform.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="retireNativePlatformFundedChildStorageV1");
if(!owner)throw Error("Actual Native funded retirement owner required");
const script=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return retireNativePlatformFundedChildStorageV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

test.each(rows)("$name", async row=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const parent={root:"/parent/m"},writer={},enrollment={},cleanup={};
 const request={directory:"/sibling",filesystemBytes:64*2**20,maximumPhysicalBytes:65*2**20};
 const reservation={allocation:{kind:"compiler-state",phase:"committed",child:request},backing:{root:parent.root}};
 const control={},actual={},completion={};
 const events:string[]=[];
 const child={withExclusiveMaintenance:async(_input:unknown,run:(port:object,guard:object)=>Promise<void>)=>{
  await run({},writer);return {acquired:true};
 }};
 const ports={
  requireNativePlatformImageV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},
  readNativeStorageReservationPolicyV1:()=>({root:parent.root,leaseDirectory:"/leases"}),existsSync:()=>row.path!=="absent",
  withNativePlatformImageOperationV1:(_parent:object,_control:object,run:(held:object)=>unknown)=>run(control),
  withIssuedResourceOperationV1:(_control:object,run:()=>unknown)=>run(),
  withAcceptedPhysicalCleanupV1:(_control:object,_policy:object,run:(owner:object,phase:object)=>Promise<void>)=>run(enrollment,actual),
  acceptNativeStorageCleanupV1:async()=>cleanup,
  requireNativeStorageChildCleanupV1:(owner:object,held:object,selected:object,backing:object)=>{
   expect([owner,held,selected,backing]).toEqual([cleanup,enrollment,request,parent]);return request;
  },
  withNativePlatformChildStorageV1:async(backing:object,options:{directory:string;control:object},run:(image:object)=>Promise<void>)=>{
   expect([backing,options.directory,options.control]).toEqual([parent,request.directory,actual]);
   await run(child);events.push("reader-closed");
  },
  nativePlatformImageBackendV1:(image:object)=>image===parent?row.parentBackend:row.childBackend,
  nativeStorageOperationsV1:(backend:string)=>({...(backend==="mounted-image"&&row.path!=="missing"?{fundedRetirementPending:(directory:string)=>{expect(directory).toBe(request.directory);events.push("pending");return row.path.startsWith("resume-");},resumeFundedChild:async(backing:object,options:{directory:string;control:object},owner:object,held:object,selected:object,phase:string)=>{expect([backing,options.directory,options.control,owner,held,selected,phase]).toEqual([parent,request.directory,actual,cleanup,enrollment,request,"committed"]);events.push("resume");if(row.path==="resume-fail")throw Error("resume refused");return row.path==="resume-done"?completion:"present";},finishFundedChild:async(backing:object,options:{directory:string;control:object},owner:object,held:object,selected:object,proof:object)=>{expect([backing,options.directory,options.control,owner,held,selected,proof]).toEqual([parent,request.directory,actual,cleanup,enrollment,request,completion]);events.push("finish");}}:{}),retireFundedChild:async(image:object,guard:object,owner:object,held:object,selected:object)=>{
   expect([image,guard,owner,held,selected]).toEqual([child,writer,cleanup,enrollment,request]);events.push(backend);
   return row.path==="new-done"?completion:undefined;
  } }),
  beginAcceptedPhysicalCleanupV1:async()=>{events.push("cleanup-began");},
  settleSuccessfulNativeStorageChildV1:async(owner:object,held:object,guard:object)=>{
   expect([owner,held,guard]).toEqual([cleanup,enrollment,writer]);events.push("settled");
  },
  settleVerifiedNativeStorageChildV1:async(owner:object,held:object,proof:object)=>{expect([owner,held,proof]).toEqual([cleanup,enrollment,completion]);events.push("verified-settle");},
  settleAbsentNativeStorageChildV1:async(owner:object,held:object)=>{expect([owner,held]).toEqual([cleanup,enrollment]);events.push("absent-settle");},
  withNativeStorageCleanupV1:async(owner:object,body:()=>Promise<void>)=>{expect(owner).toBe(cleanup);events.push("retained");await body();},
 };
 const run=new Function(...Object.keys(ports),script)(...Object.values(ports));
 const db=new Database(":memory:");
 try{
  const result=db.query(`select case ?1 when 'ordinary' then json_array('pending',?2,'reader-closed','cleanup-began','settled') when 'resume-present' then json_array('pending','resume',?2,'reader-closed','cleanup-began','settled') when 'resume-done' then json_array('pending','resume','cleanup-began','verified-settle','finish') when 'new-done' then json_array('pending',?2,'reader-closed','cleanup-began','verified-settle','finish') when 'absent' then json_array('pending','cleanup-began','absent-settle') when 'missing' then json_array('cleanup-began','retained') when 'resume-fail' then json_array('pending','resume','cleanup-began','retained') end as events`).get(row.path,row.childBackend) as {events:string};
  expect(row.retireBackend).toBe(row.childBackend);
  if(row.path==="missing"||row.path==="resume-fail")await expect(run(parent,reservation,control,control,{})).rejects.toThrow();else await run(parent,reservation,control,control,{});
  expect(events).toEqual(JSON.parse(result.events));
 }finally{db.close();}
});

test.each(settlementRows)("$name: completion is verified before parent charge retirement",async row=>{
 expect(new Ajv().validate(settlementSchema,settlementRows)).toBe(true);
 const source=ts.createSourceFile("storage.ts",readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="settleVerifiedNativeStorageChildV1");if(!owner)throw Error("Actual funded settlement owner required");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return settleVerifiedNativeStorageChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const cleanup={},enrollment={},completion={},request={},sourceScope={allocation:{phase:row.phase}},scope={source:sourceScope},events:string[]=[];let calls=0;
 const ports={allocationCleanups:new WeakMap([[cleanup,scope]]),requireNativeStorageChildCleanupV1:(actual:unknown,accepted:unknown,_child:unknown,_parent:unknown,phase:string)=>{expect([actual,accepted,phase]).toEqual([cleanup,enrollment,row.phase]);return request;},nativeStorageOperationsV1:(backend:string)=>{expect(backend).toBe("mounted-image");return row.fault==="missing"?{}:{requireFundedRetirementCompletion:async(proof:unknown,actual:unknown,accepted:unknown,child:unknown)=>{expect([proof,actual,accepted,child]).toEqual([completion,cleanup,enrollment,request]);events.push("verify");if(++calls===(row.fault==="first"?1:row.fault==="second"?2:0))throw Error("verification refused");}};},checkAcceptedPhysicalCleanupV1:()=>{},requireArtifactDescriptorClosureV1:()=>{},retireNativeStorageChildChargeV1:async(actual:unknown,original:unknown,accepted:unknown,authorize:Function,verify:Function)=>{expect([actual,original,accepted]).toEqual([cleanup,sourceScope,enrollment]);authorize();await verify();events.push("charge");}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select (?1 in ('committed','retiring') and ?2='none') as charged").get(row.phase,row.fault) as {charged:number};expect(Boolean(oracle.charged)).toBe(row.charged);
 if(row.charged)await run(cleanup,enrollment,completion);else await expect(run(row.fault==="owner"?{}:cleanup,enrollment,completion)).rejects.toThrow();expect(events.includes("charge")).toBe(row.charged);if(row.charged)expect(events).toEqual(["verify","verify","charge"]);if(row.fault==="second")expect(events).toEqual(["verify","verify"]);
});
