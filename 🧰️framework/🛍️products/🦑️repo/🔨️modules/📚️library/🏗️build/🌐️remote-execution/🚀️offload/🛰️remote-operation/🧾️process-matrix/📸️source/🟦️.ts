import {isAbsolute,join,posix,relative,sep,win32} from "node:path";
import {lstat,realpath} from "node:fs/promises";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,verifyCheckoutSnapshotV1,visitCheckoutSnapshotRowLinesV1,withExistingCheckoutSnapshotV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import snapshotSchema from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import devSchema from "../../../../../../🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {processMatrixWorkerInvocationV1,readProcessMatrixWorkerTerminalV1,type ProcessMatrixWorkerEvidenceV1,type ProcessMatrixWorkerInvocationV1} from "../🟦️.ts";
import type {RemoteOperationRequestV1} from "../../📐️policy/🟦️.ts";

function requestedRoot(workspace:string,digest:string):string{
 const id=checkoutSnapshotIdV1(digest);
 return join(checkoutSnapshotBaseV1(workspace),id);
}

/** 🔗️ Whether a captured dependency link is relative and stays inside its portable source tree. */
export function isPortableProcessNodeLinkV1(path:string,target:string):boolean{
 if(!target||target.includes("\0")||isAbsolute(target)||win32.isAbsolute(target)||/^[A-Za-z]:/u.test(target))return false;
 const name=posix.normalize(posix.join(posix.dirname(path),target.replaceAll("\\","/")));
 return name!==".."&&!name.startsWith("../")&&!posix.isAbsolute(name);
}

/** 🧳️ Rejects unproved dependency bindings without materializing the captured ledger. */
export async function requirePortableProcessCutV1(held:Readonly<{root:string;digest:string;portableDependencyBindings?:true}>,signal:AbortSignal):Promise<void>{
 signal.throwIfAborted();if(held.portableDependencyBindings!==true)throw Error("Portable Process dependency selection required");
 const root=await realpath(held.root),rows=join(root,checkoutSnapshotProtocolV1().rowsName),facts=await lstat(rows);signal.throwIfAborted();
 if(!facts.isFile()||facts.isSymbolicLink()||facts.size>snapshotSchema.definitions.ReusePolicy.const.maximumRowsBytes)throw Error("Bounded portable Process source ledger required");
 const observed=await visitCheckoutSnapshotRowLinesV1(root,facts.size,signal,async line=>{
  signal.throwIfAborted();if(!line.startsWith("l\t"))return;
  const fields=line.split("\t"),path=fields[1],target=fields[2];if(fields.length!==3||!path||target===undefined)throw Error("Valid portable Process source row required");
  if(posix.basename(path)!=="node_modules")return;
  if(!isPortableProcessNodeLinkV1(path,target))throw Error("Portable Process dependency link required");
  const actual=await realpath(join(root,...path.split("/"))),inside=relative(root,actual);signal.throwIfAborted();
  if(isAbsolute(inside)||inside===".."||inside.startsWith(".."+sep))throw Error("Portable Process dependency link required");
 });
 if(observed.bytes!==facts.size||observed.digest!==held.digest)throw Error("Exact portable Process source ledger required");signal.throwIfAborted();
}

/** 📸️ Holds and byte-verifies the requested worker-local cut throughout one operation callback. */
export async function withProcessMatrixWorkerSourceV1<T>(workspace:string,request:RemoteOperationRequestV1,worker:string,signal:AbortSignal,body:(scope:Readonly<{invocation:ProcessMatrixWorkerInvocationV1;argv:readonly string[];sourceRoot:string}>)=>Promise<T>):Promise<T>{
 const {invocation,argv}=processMatrixWorkerInvocationV1(request,worker);if(typeof body!=="function")throw Error("Process matrix worker callback required");
 const root=requestedRoot(workspace,invocation.sourceDigest);
 return withExistingCheckoutSnapshotV1(workspace,root,signal,async held=>{
  const check=async()=>{signal.throwIfAborted();if(held.digest!==invocation.sourceDigest)throw Error("Exact retained Process cut required");const proof=await verifyCheckoutSnapshotV1(held.root,{signal,strictLinks:true});if(!proof.ok||proof.digest!==invocation.sourceDigest)throw Error("Unchanged retained Process cut required");await requirePortableProcessCutV1(held,signal);};
  await check();const result=await body(Object.freeze({invocation,argv,sourceRoot:held.root}));await check();return result;
 });
}

/** 🪢️ Lends the verified snapshot across the external worker's begin, terminal and disposal callbacks. */
export async function beginProcessMatrixWorkerSourceV1(workspace:string,request:RemoteOperationRequestV1,worker:string,signal:AbortSignal):Promise<Readonly<{invocation:ProcessMatrixWorkerInvocationV1;argv:readonly string[];sourceRoot:string;finish:(exitCode:number,stdout:string)=>Promise<ProcessMatrixWorkerEvidenceV1>;dispose:()=>void;closed:Promise<void>}>>{
 type Decision=Readonly<{kind:"finish";exitCode:number;stdout:string}|{kind:"dispose"}>;
 let decide!:(decision:Decision)=>void,accept!:(scope:Readonly<{invocation:ProcessMatrixWorkerInvocationV1;argv:readonly string[];sourceRoot:string}>)=>void,reject!:(error:unknown)=>void,state:"open"|"settled"="open";
 const decision=new Promise<Decision>(resolve=>{decide=resolve;}),ready=new Promise<Readonly<{invocation:ProcessMatrixWorkerInvocationV1;argv:readonly string[];sourceRoot:string}>>((yes,no)=>{accept=yes;reject=no;});
 const dispose=()=>{if(state==="open"){state="settled";decide({kind:"dispose"});}},abort=()=>dispose();signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
 const work=withProcessMatrixWorkerSourceV1(workspace,request,worker,signal,async scope=>{accept(scope);const end=await decision;if(end.kind!=="finish")throw Error("Retained Process worker scope disposed");return readProcessMatrixWorkerTerminalV1(scope.invocation,end.exitCode,end.stdout);});
 void work.catch(reject);const closed=work.then(()=>{},()=>{}).finally(()=>signal.removeEventListener("abort",abort));
 const scope=await ready;
 return Object.freeze({...scope,closed,dispose,finish:async(exitCode:number,stdout:string)=>{if(state!=="open")throw Error("Live retained Process worker scope required");state="settled";decide({kind:"finish",exitCode,stdout});return work;}});
}

/** 🧰️ Reuses a locally held cut or constrains the owned child to reproduce an absent one before it runs the matrix. */
export async function beginProcessMatrixWorkerCommandSourceV1(workspace:string,request:RemoteOperationRequestV1,worker:string,signal:AbortSignal){
 const {invocation}=processMatrixWorkerInvocationV1(request,worker);
 signal.throwIfAborted();
 const present=await lstat(requestedRoot(workspace,invocation.sourceDigest)).then(()=>true,error=>{if(error.code!=="ENOENT")throw error;return false;});
 if(present)return beginProcessMatrixWorkerSourceV1(workspace,request,worker,signal);
 const {prefix,captureCutFlag}=devSchema.$defs.ProcessMatrixProtocol.const,argv=Object.freeze([...prefix,captureCutFlag+"="+invocation.sourceDigest]);
 let active=true;
 return Object.freeze({invocation,argv,closed:Promise.resolve(),dispose:()=>{active=false;},async finish(exitCode:number,stdout:string){
  if(!active)throw Error("Live Process matrix worker command required");
  active=false;
  signal.throwIfAborted();
  const evidence=readProcessMatrixWorkerTerminalV1(invocation,exitCode,stdout);
  return withProcessMatrixWorkerSourceV1(workspace,request,worker,signal,async()=>evidence);
 }});
}
