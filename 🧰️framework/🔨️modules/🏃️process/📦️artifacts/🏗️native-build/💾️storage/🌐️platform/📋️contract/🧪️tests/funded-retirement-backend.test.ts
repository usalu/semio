import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./funded-retirement-backend.json" with {type:"json"};

const source=ts.createSourceFile("platform.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="retireNativePlatformFundedChildStorageV1");
if(!owner)throw Error("Actual Native funded retirement owner required");
const script=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return retireNativePlatformFundedChildStorageV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

test.each(rows)("$name", async row=>{
 const parent={root:"/parent/m"},writer={},enrollment={},cleanup={};
 const request={directory:"/sibling",filesystemBytes:64*2**20,maximumPhysicalBytes:65*2**20};
 const reservation={allocation:{kind:"compiler-state",phase:"committed",child:request},backing:{root:parent.root}};
 const control={},actual={};
 const events:string[]=[];
 const child={withExclusiveMaintenance:async(_input:unknown,run:(port:object,guard:object)=>Promise<void>)=>{
  await run({},writer);return {acquired:true};
 }};
 const ports={
  requireNativePlatformImageV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},
  readNativeStorageReservationPolicyV1:()=>({root:parent.root,leaseDirectory:"/leases"}),existsSync:()=>true,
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
  nativeStorageOperationsV1:(backend:string)=>({retireFundedChild:async(image:object,guard:object,owner:object,held:object,selected:object)=>{
   expect([image,guard,owner,held,selected]).toEqual([child,writer,cleanup,enrollment,request]);events.push(backend);
  } }),
  beginAcceptedPhysicalCleanupV1:async()=>{events.push("cleanup-began");},
  settleSuccessfulNativeStorageChildV1:async(owner:object,held:object,guard:object)=>{
   expect([owner,held,guard]).toEqual([cleanup,enrollment,writer]);events.push("settled");
  },
 };
 const run=new Function(...Object.keys(ports),script)(...Object.values(ports));
 const db=new Database(":memory:");
 try{
  const result=db.query("select json_array(?1,'reader-closed','cleanup-began','settled') as events").get(row.childBackend) as {events:string};
  expect(row.retireBackend).toBe(JSON.parse(result.events)[0]);
  await run(parent,reservation,control,control,{});
  expect(events).toEqual(JSON.parse(result.events));
 }finally{db.close();}
});
