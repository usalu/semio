import {join,resolve} from "node:path";
import {randomBytes} from "node:crypto";
import {readdir} from "node:fs/promises";
import {requireIssuedResourceControlRefinementV1,scriptInvocationEnvironment,withIssuedResourceControlV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {withOwnedCommandChannelV1,readOwnedCommandChannelLineV1,writeOwnedCommandChannelV1,type OwnedCommandChannelV1} from "@semio-tech/process/execution";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../🏗️build/📥️caller/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../🌱️birth/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import wireSchema from "./🧬️schema/📨️child.json" with {type:"json"};

export type PlaygroundSourceCutV1=Readonly<{version:1;sourceRoot:string;sourceDigest:string}>;
const cuts=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;argv:readonly string[]}>>();
const receivedCuts=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl}>>();

/** 🛂️ Requires the actual cut held by this exact live Original. */
export function requireOwnedPlaygroundSourceCutV1(invocation:ScriptInvocation,value:unknown):PlaygroundSourceCutV1{
 if(!value||typeof value!=="object")throw Error("Actual held playground source cut required");
 const owner=cuts.get(value);
 if(!owner||owner.invocation!==invocation)throw Error("Actual held playground source cut required");
 checkResourceLeaseControl(owner.control);
 return value as PlaygroundSourceCutV1;
}

/** 📸️ Retains one observed checkout cut inside the exact issued React s request. */
export async function withOwnedPlaygroundSourceCutV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const request=rootDevPlaygroundRequestV1(argv);
 if(!request||request.variant!=="s"||request.renderer!=="react")throw Error("Exact React s playground request required");
 const original=readOwnedBuildInvocationV1(workspace,invocation,argv);
 if(original.buildMode!==request.profile||resolve(workspace)!==original.workspaceRoot)throw Error("Original playground source and profile required");
 return withIssuedResourceControlV1(invocation,"dev:playground:source-cut",0,async control=>{
  checkResourceLeaseControl(control);
  const excluded=new Set(checkoutSnapshotProtocolV1().excludeRootEntries),rootEntries=async()=>Object.freeze((await readdir(workspace)).filter(name=>!excluded.has(name)).sort());
  const entries=await rootEntries();checkResourceLeaseControl(control);
  const snapshot=await captureCheckoutSnapshotV1({workspace,entries,signal:control.signal,onProgress:()=>checkResourceLeaseControl(control)});
  if(JSON.stringify(entries)!==JSON.stringify(await rootEntries()))throw Error("Playground source root entries changed during capture");
  checkResourceLeaseControl(control);
  const proof=await requireCheckoutSnapshotRootV1(snapshot.root,workspace);
  if(proof.digest!==snapshot.digest)throw Error("Captured playground source digest changed");
  const cut=Object.freeze({version:1 as const,sourceRoot:snapshot.root,sourceDigest:proof.digest});
  if(validateJsonSchemaSubset(schema,cut).length)throw Error("Closed playground source cut required");
  cuts.set(cut,{invocation,control,workspace:resolve(workspace),argv:Object.freeze([...argv])});
  try{
   const result=await body(cut,control);
   checkResourceLeaseControl(control);
   return result;
  }finally{cuts.delete(cut);}
 });
}

/** 🚸️ Runs the exact original request as a child while retaining its source-cut channel. */
export async function withOwnedPlaygroundCutChildV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,body:(channel:OwnedCommandChannelV1)=>Promise<T>){
 requireOwnedPlaygroundSourceCutV1(invocation,cut);
 const owner=cuts.get(cut)!;requireIssuedResourceControlRefinementV1(owner.control,control);
 const original=readOwnedBuildInvocationV1(owner.workspace,invocation,owner.argv);
 const proof=await requireCheckoutSnapshotRootV1(cut.sourceRoot,owner.workspace);
 if(proof.digest!==cut.sourceDigest)throw Error("Held playground source proof changed");
 return withOwnedCommandChannelV1(process.execPath,[join(cut.sourceRoot,"📜️script.ts"),...owner.argv],cut.sourceRoot,{control,env:scriptInvocationEnvironment(invocation,process.env),output:{maximumBytes:Math.min(65536,original.native.transport.maximumBytes),maximumLines:Math.min(512,original.native.transport.maximumLines)}},async channel=>{
  const line=await readOwnedCommandChannelLineV1(channel);
  if(line===null||line.length>1024)throw Error("Bounded playground child hello required");
  const hello=JSON.parse(line) as {version:1;kind:"hello";pid:number;nonce:string};
  if(validateJsonSchemaSubset(wireSchema.definitions.Hello,hello).length||hello.pid!==channel.pid)throw Error("Exact playground child hello required");
  requireOwnedPlaygroundSourceCutV1(invocation,cut);checkResourceLeaseControl(control);
  await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify({version:1,kind:"cut",parent:process.pid,nonce:hello.nonce,cut})+"\n"});
  return body(channel);
 });
}

/** 📥️ Receives the parent's cut through this child's owned input pipe. */
export async function receiveOwnedPlaygroundCutV1(invocation:ScriptInvocation,argv:readonly string[]):Promise<PlaygroundSourceCutV1>{
 const capabilities=invocation.capabilities as {workspaceRoot?:unknown};
 if(typeof capabilities.workspaceRoot!=="string")throw Error("Original playground workspace required");
 const request=rootDevPlaygroundRequestV1(argv),original=readOwnedBuildInvocationV1(capabilities.workspaceRoot,invocation,argv);
 if(!request||request.variant!=="s"||request.renderer!=="react"||request.profile!==original.buildMode)throw Error("Exact original React s request required");
 const nonce=randomBytes(32).toString("hex");process.stdout.write(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce})+"\n");
 const line=await new Promise<string>((accept,reject)=>{
  let bytes=Buffer.alloc(0);const clean=()=>{process.stdin.off("data",data);process.stdin.off("end",end);process.stdin.off("error",fail);invocation.control.signal.removeEventListener("abort",abort);process.stdin.pause();};
  const fail=(error:unknown)=>{clean();reject(error);};
  const data=(chunk:Buffer)=>{if(chunk.length>2048-bytes.length)return fail(Error("Bounded playground cut frame required"));bytes=Buffer.concat([bytes,chunk]);const end=bytes.indexOf(10);if(end<0)return;if(end!==bytes.length-1)return fail(Error("One playground cut frame required"));clean();accept(bytes.subarray(0,end).toString("utf8"));};
  const end=()=>fail(Error("Playground parent channel closed")),abort=()=>fail(invocation.control.signal.reason);process.stdin.on("data",data);process.stdin.once("end",end);process.stdin.once("error",fail);invocation.control.signal.addEventListener("abort",abort,{once:true});if(invocation.control.signal.aborted)abort();else process.stdin.resume();
 });
 const frame=JSON.parse(line) as {parent:number;nonce:string;cut:PlaygroundSourceCutV1};
 if(validateJsonSchemaSubset(wireSchema.definitions.Cut,frame).length||frame.parent!==process.ppid||frame.nonce!==nonce)throw Error("Actual playground parent cut required");
 const proof=await requireCheckoutSnapshotRootV1(frame.cut.sourceRoot,original.workspaceRoot);
 if(proof.digest!==frame.cut.sourceDigest)throw Error("Playground child source proof changed");
 return Object.freeze({...frame.cut});
}

/** 🛂️ Requires the actual cut retained by this exact live child Original. */
export function requireReceivedPlaygroundCutV1(invocation:ScriptInvocation,value:unknown):PlaygroundSourceCutV1{
 if(!value||typeof value!=="object")throw Error("Actual received playground source cut required");
 const owner=receivedCuts.get(value);
 if(!owner||owner.invocation!==invocation)throw Error("Actual received playground source cut required");
 checkResourceLeaseControl(owner.control);return value as PlaygroundSourceCutV1;
}

/** 📨️ Retains the received source cut for the child's issued operation lifetime. */
export async function withReceivedPlaygroundCutV1<T>(invocation:ScriptInvocation,argv:readonly string[],body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const stop=new AbortController(),lost=()=>stop.abort(Error("Playground parent channel closed")),unexpected=()=>stop.abort(Error("Unexpected playground parent frame"));
 process.stdin.once("end",lost);process.stdin.once("close",lost);
 try{return await withIssuedResourceControlV1(invocation,"dev:playground:received-cut",0,async control=>{
  const cut=await receiveOwnedPlaygroundCutV1(invocation,argv);
  checkResourceLeaseControl(control);receivedCuts.set(cut,{invocation,control});process.stdin.on("data",unexpected);process.stdin.resume();
  try{const result=await body(cut,control);checkResourceLeaseControl(control);return result;}finally{receivedCuts.delete(cut);process.stdin.off("data",unexpected);process.stdin.pause();}
 },stop.signal);}finally{process.stdin.off("end",lost);process.stdin.off("close",lost);}
}
