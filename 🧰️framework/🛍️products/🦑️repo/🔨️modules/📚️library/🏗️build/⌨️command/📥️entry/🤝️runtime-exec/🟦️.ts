import {lstatSync,readFileSync,realpathSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {join,resolve} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,verifyCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedScriptInvocationV1,withScriptInvocationSignalV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,streamOwnedCommandChannelV1,writeOwnedCommandChannelV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.$defs.Protocol.const;
type Facts=Readonly<{origin:string;executionRoot:string;runtimeDigest:string;signal:AbortSignal;device:bigint;inode:bigint}>;
type Frame=Readonly<{parent:number;nonce:string;runtimeDigest:string;device:string;inode:string}>;
const received=new WeakMap<ScriptInvocation,Facts>();
export const heldExecChannelEnvironmentV1=protocol.environment;

/** 🧾️ Requires one closed frame to agree with its actual parent, nonce and physical receipt. */
export function readHeldExecFrameV1(value:unknown,expected:Frame):Frame{
 if(validateJsonSchemaSubset(schema.$defs.Frame,value).length)throw Error("Closed held exec frame required");const frame=value as Frame;
 if(frame.parent!==expected.parent||frame.nonce!==expected.nonce||frame.runtimeDigest!==expected.runtimeDigest||frame.device!==expected.device||frame.inode!==expected.inode)throw Error("Exact held exec parent frame required");return Object.freeze({...frame});
}

/** 🔐️ Requires the live received kernel channel and its exact physical runtime. */
export function requireReceivedExecRuntimeV1(invocation:ScriptInvocation):Facts{
 const facts=received.get(invocation);if(!facts)throw Error("Live received exec runtime required");requireIssuedScriptInvocationV1(invocation);facts.signal.throwIfAborted();const actual=lstatSync(facts.executionRoot,{bigint:true});if(!actual.isDirectory()||actual.isSymbolicLink()||actual.dev!==facts.device||actual.ino!==facts.inode)throw Error("Held exec runtime identity changed");return facts;
}

/** 🔎️ Reports only an actually live received exec scope, when one exists. */
export function receivedExecRuntimeV1(invocation:ScriptInvocation):Facts|undefined{return received.has(invocation)?requireReceivedExecRuntimeV1(invocation):undefined;}

/** 📤️ Holds the parent-issued runtime and delivers sealed source alongside its private channel. */
export async function withHeldExecKernelV1(invocation:ScriptInvocation,control:ResourceLeaseControl,argv:readonly string[],environment:Readonly<Record<string,string|undefined>>,source:string):Promise<boolean>{
 const {heldRuntimeExecInvocationV1}=await import("../../../../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts"),facts=heldRuntimeExecInvocationV1(invocation);if(!facts)return false;
 requireIssuedResourceControlInvocationV1(control,invocation);const identity=lstatSync(facts.executionRoot,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Physical held exec runtime required");const sinks={stdout:process.stdout,stderr:process.stderr};
 const result=await withOwnedResidentCommandChannelV1(process.execPath,argv,process.cwd(),{control,env:{...environment,[protocol.environment]:"1"},output:{maximumBytes:65536,maximumLines:512},auxiliaryInput:{version:1,text:source},sinks},async channel=>{
  const line=await readOwnedCommandChannelLineV1(channel);if(line===null||Buffer.byteLength(line)>protocol.maximumFrameBytes)throw Error("Bounded held exec hello required");const hello=JSON.parse(line) as {pid:number;nonce:string};if(validateJsonSchemaSubset(schema.$defs.Hello,hello).length||hello.pid!==channel.pid)throw Error("Exact held exec child required");
  requireIssuedResourceControlInvocationV1(control,invocation);if(!heldRuntimeExecInvocationV1(invocation))throw Error("Live held exec parent required");const current=lstatSync(facts.executionRoot,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==identity.dev||current.ino!==identity.ino)throw Error("Held exec runtime identity changed");
  const frame={version:1,kind:"held-exec",parent:process.pid,nonce:hello.nonce,runtimeDigest:facts.runtimeDigest,device:String(identity.dev),inode:String(identity.ino)};if(validateJsonSchemaSubset(schema.$defs.Frame,frame).length)throw Error("Closed held exec frame required");await streamOwnedCommandChannelV1(channel,sinks);await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});
 });
 if(result.value.status!==0)throw Error("Held exec kernel failed: "+String(result.value.status??result.value.signal));return true;
}

/** 📬️ Reads only a bounded frame from the actual parent and reports pipe closure. */
export async function withHeldExecFrameChannelV1<T>(body:(value:unknown,nonce:string,signal:AbortSignal)=>Promise<T>):Promise<T>{
 const nonce=randomBytes(16).toString("hex"),stop=new AbortController();process.stdout.write(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce})+"\n");
 const value=await new Promise<unknown>((accept,reject)=>{let bytes=Buffer.alloc(0);const clean=()=>{process.stdin.off("data",data);process.stdin.off("end",end);process.stdin.off("error",reject);};const end=()=>{clean();reject(Error("Held exec parent closed"));};const data=(chunk:Buffer)=>{bytes=Buffer.concat([bytes,chunk]);if(bytes.length>protocol.maximumFrameBytes){clean();reject(Error("Bounded held exec frame required"));return;}const index=bytes.indexOf(10);if(index<0)return;if(index!==bytes.length-1){clean();reject(Error("One held exec frame required"));return;}clean();try{accept(JSON.parse(bytes.subarray(0,index).toString("utf8")));}catch(error){reject(error);}};process.stdin.on("data",data);process.stdin.once("end",end);process.stdin.once("error",reject);process.stdin.resume();});
 if(validateJsonSchemaSubset(schema.$defs.Frame,value).length||(value as Frame).parent!==process.ppid||(value as Frame).nonce!==nonce)throw Error("Exact held exec parent frame required");
 const closed=()=>stop.abort(Error("Held exec parent closed"));process.stdin.once("end",closed);process.stdin.once("error",closed);if(process.stdin.readableEnded||process.stdin.destroyed)closed();
 try{stop.signal.throwIfAborted();return await body(value,nonce,stop.signal);}finally{process.stdin.off("end",closed);process.stdin.off("error",closed);process.stdin.pause();}
}

/** 📥️ Reauthenticates the live parent's channel before granting a local kernel scope. */
export async function withReceivedExecRuntimeV1<T>(original:ScriptInvocation,body:(invocation:ScriptInvocation)=>Promise<T>):Promise<T>{
 requireIssuedScriptInvocationV1(original);const authority=readNativeCallerAuthorityV1(original.capabilities),caller=authority.original;if(authority.role!=="build-orchestration"||!("arguments" in caller)||caller.arguments[0]!=="repo"||caller.arguments[1]!=="exec")throw Error("Original repository exec caller required");
 return withHeldExecFrameChannelV1(async(value,nonce,signal)=>{
 const root=resolve(authority.codeRoot),identity=lstatSync(root,{bigint:true});if(root===resolve(authority.repositoryRoot)||realpathSync(root)!==root||!identity.isDirectory()||identity.isSymbolicLink())throw Error("Exact held exec runtime identity required");
 const receiptPath=join(root,".snapshot.json"),receiptFile=lstatSync(receiptPath);if(!receiptFile.isFile()||receiptFile.isSymbolicLink()||receiptFile.size>65536)throw Error("Physical held exec runtime receipt required");const receipt=JSON.parse(readFileSync(receiptPath,"utf8")) as {origin?:unknown;digest?:unknown};if(receipt.origin!==authority.repositoryRoot||typeof receipt.digest!=="string")throw Error("Exact held exec runtime receipt required");const frame=readHeldExecFrameV1(value,{parent:process.ppid,nonce,runtimeDigest:receipt.digest,device:String(identity.dev),inode:String(identity.ino)}),previous=process.env[protocol.environment];delete process.env[protocol.environment];
 try{const id=checkoutSnapshotIdV1(frame.runtimeDigest),source=join(checkoutSnapshotBaseV1(authority.repositoryRoot),id);return await withExistingCheckoutSnapshotV1(authority.repositoryRoot,source,AbortSignal.any([original.control.signal,signal]),async snapshot=>{
  if(snapshot.digest!==frame.runtimeDigest)throw Error("Exact retained exec runtime required");const proof=await verifyCheckoutSnapshotV1(root,{strictLinks:true,boundDependencies:true,signal:AbortSignal.any([original.control.signal,signal]),onProgress:files=>{if(files%16384===0)process.stderr.write("[exec:runtime-proof] verified "+files+" files\n");}});if(!proof.ok||proof.digest!==frame.runtimeDigest||proof.extra.length)throw Error("Exact bound exec runtime required");
  const {requirePinnedWorkspaceBindingsV1}=await import("../../../../🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🟦️.ts");requirePinnedWorkspaceBindingsV1(authority.repositoryRoot,root);
  return withScriptInvocationSignalV1(original,signal,async invocation=>{const facts=Object.freeze({origin:authority.repositoryRoot,executionRoot:root,runtimeDigest:frame.runtimeDigest,signal:invocation.control.signal,device:identity.dev,inode:identity.ino});received.set(invocation,facts);try{return await body(invocation);}finally{received.delete(invocation);}});
 });}finally{if(previous!==undefined)process.env[protocol.environment]=previous;}
 });
}
