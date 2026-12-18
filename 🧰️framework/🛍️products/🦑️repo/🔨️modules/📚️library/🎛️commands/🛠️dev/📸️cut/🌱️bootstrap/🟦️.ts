import {lstatSync,readFileSync,realpathSync,writeFileSync,chmodSync,openSync,readSync,fstatSync,closeSync,constants} from "node:fs";
import {randomBytes,createHash} from "node:crypto";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedScriptInvocationV1,scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,streamOwnedCommandChannelV1,writeOwnedCommandChannelV1,type OwnedCommandChannelSinksV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../🌱️birth/📨️playground-request/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.$defs.Protocol.const;
type Held=Readonly<{origin:string;executionRoot:string;runtimeDigest:string;sourceDigest?:string;argv:readonly string[];signal:AbortSignal;exec?:Readonly<{tool:string;request:readonly string[];mode?:string;bound:boolean}>}>;
const held=new WeakMap<object,Held>(),issued=new WeakMap<ScriptInvocation,Held>();
export type HeldRuntimeBootstrapV1=Readonly<{readonly __heldRuntimeBootstrapV1:unique symbol}>;
export const heldRuntimeChildFlagV1=protocol.childFlag;
const comparableExecV1=(args:readonly string[]):string=>{const out:string[]=[];for(let i=0;i<args.length;i++){const word=args[i]!;if(word==="--"){out.push(...args.slice(i));break;}if(word==="--parallel"||word==="--parallelism"){i++;continue;}if(word.startsWith("--parallel=")||word.startsWith("--parallelism="))continue;out.push(word);}return JSON.stringify(out);};

/** 🎯️ Selects only the existing retained React prototype parent route. */
export function heldRuntimePlaygroundRequestV1(argv:readonly string[]):boolean{
 const row=rootDevPlaygroundRequestV1(argv);return !!row&&row.renderer===protocol.renderer&&row.profile===protocol.profile&&typeof row.sourceCutDigest==="string"&&new RegExp(protocol.digestPattern,"u").test(row.sourceCutDigest);
}

/** 🎛️ Selects only the repository's declared exec operation with an actual command. */
export async function heldRuntimeExecRequestV1(argv:readonly string[],environment:NodeJS.ProcessEnv):Promise<boolean>{
 if(argv[0]!==protocol.execNamespace)return false;
 const {parseBuildInvocationV1}=await import("../../../../🏗️build/🧭️invocation/🟦️.ts");
 try{const parsed=parseBuildInvocationV1(argv.slice(1),environment),boundary=parsed.args.indexOf(protocol.execBoundary);return parsed.args[0]===protocol.execOperation&&boundary>=0&&boundary<parsed.args.length-1;}catch{return false;}
}

/** 🧷️ Holds the exact runtime generation for an original repository exec request. */
export async function withHeldRuntimeExecBootstrapV1<T>(executionRoot:string,argv:readonly string[],signal:AbortSignal,environment:NodeJS.ProcessEnv,body:(token:HeldRuntimeBootstrapV1,facts:Readonly<{origin:string;executionRoot:string}>)=>Promise<T>):Promise<T>{
 if(!await heldRuntimeExecRequestV1(argv,environment)||resolve(executionRoot)!==executionRoot||typeof body!=="function")throw Error("Exact retained repository exec request required");
 const path=join(executionRoot,".snapshot.json"),file=lstatSync(path);if(!file.isFile()||file.isSymbolicLink()||file.size>65536)throw Error("Actual bounded runtime snapshot receipt required");
 const receipt=JSON.parse(readFileSync(path,"utf8")) as {origin?:unknown};if(typeof receipt.origin!=="string"||!isAbsolute(receipt.origin)||resolve(receipt.origin)!==receipt.origin||receipt.origin===executionRoot)throw Error("Actual original runtime snapshot origin required");
 const {parseBuildInvocationV1}=await import("../../../../🏗️build/🧭️invocation/🟦️.ts"),selected=parseBuildInvocationV1(argv.slice(1),environment),origin=receipt.origin;
 return withExistingCheckoutSnapshotV1(origin,executionRoot,signal,async runtime=>{
  if(runtime.origin!==origin||runtime.root!==executionRoot)throw Error("Exact held runtime snapshot required");
  const token=Object.freeze({}) as HeldRuntimeBootstrapV1,scope=Object.freeze({origin,executionRoot,runtimeDigest:runtime.digest,argv:Object.freeze([...argv]),signal,exec:Object.freeze({tool:selected.tool,request:Object.freeze(["repo",...selected.args]),bound:false,...environment.SEMIO_BUILD_MODE===undefined?{}:{mode:environment.SEMIO_BUILD_MODE}})});held.set(token,scope);try{return await body(token,Object.freeze({origin,executionRoot}));}finally{held.delete(token);}
 });
}

/** 🪪️ Returns only the live exact exec scope held by this module graph. */
export function requireHeldRuntimeExecTokenV1(token:HeldRuntimeBootstrapV1,workspace:string,argv:readonly string[]):Readonly<{origin:string;executionRoot:string;bound:boolean}>{
 const scope=held.get(token);if(!scope?.exec||scope.signal.aborted||scope.origin!==resolve(workspace)||JSON.stringify(scope.argv)!==JSON.stringify(argv))throw Error("Exact held repository exec scope required");return Object.freeze({origin:scope.origin,executionRoot:scope.executionRoot,bound:scope.exec.bound});
}

/** 🧷️ Holds both managed snapshots and derives the original workspace from their verified receipts. */
export async function withHeldRuntimePlaygroundBootstrapV1<T>(executionRoot:string,argv:readonly string[],signal:AbortSignal,body:(token:HeldRuntimeBootstrapV1,facts:Readonly<{origin:string;executionRoot:string}>)=>Promise<T>):Promise<T>{
 if(!heldRuntimePlaygroundRequestV1(argv)||resolve(executionRoot)!==executionRoot||typeof body!=="function")throw Error("Exact retained playground bootstrap request required");
 const receiptPath=join(executionRoot,".snapshot.json"),file=lstatSync(receiptPath);if(!file.isFile()||file.isSymbolicLink()||file.size>65536)throw Error("Actual bounded runtime snapshot receipt required");
 const receipt=JSON.parse(readFileSync(receiptPath,"utf8")) as {origin?:unknown};if(typeof receipt.origin!=="string"||!isAbsolute(receipt.origin)||resolve(receipt.origin)!==receipt.origin||receipt.origin===executionRoot)throw Error("Actual original runtime snapshot origin required");
 const request=rootDevPlaygroundRequestV1(argv)!,origin=receipt.origin,sourceDigest=request.sourceCutDigest!;
 const sourceId=checkoutSnapshotIdV1(sourceDigest);
 return withExistingCheckoutSnapshotV1(origin,executionRoot,signal,async runtime=>withExistingCheckoutSnapshotV1(origin,join(checkoutSnapshotBaseV1(origin),sourceId),signal,async source=>{
  if(runtime.origin!==origin||runtime.root!==executionRoot||source.digest!==sourceDigest)throw Error("Exact held runtime and playground snapshots required");
  const token=Object.freeze({}) as HeldRuntimeBootstrapV1,scope=Object.freeze({origin,executionRoot,runtimeDigest:runtime.digest,sourceDigest,argv:Object.freeze([...argv]),signal});held.set(token,scope);
  try{return await body(token,Object.freeze({origin,executionRoot}));}finally{held.delete(token);}
 }));
}

/** 📬️ Accepts only the live parent's bounded runtime bootstrap frame. */
export async function receiveHeldRuntimeFrameV1<T>(body:(runtimeDigest:string,signal:AbortSignal,bindingDigest:string)=>Promise<T>):Promise<T>{
 const nonce=randomBytes(16).toString("hex"),stop=new AbortController();process.stdout.write(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce})+"\n");
 const frame=await new Promise<unknown>((accept,reject)=>{let bytes=Buffer.alloc(0);const clean=()=>{process.stdin.off("data",data);process.stdin.off("end",end);process.stdin.off("error",reject);};const end=()=>{clean();reject(Error("Held runtime parent channel closed"));};const data=(chunk:Buffer)=>{bytes=Buffer.concat([bytes,chunk]);if(bytes.length>2048){clean();reject(Error("Bounded runtime frame required"));return;}const index=bytes.indexOf(10);if(index<0)return;if(index!==bytes.length-1){clean();reject(Error("One runtime frame required"));return;}clean();try{accept(JSON.parse(bytes.subarray(0,index).toString("utf8")));}catch(error){reject(error);}};process.stdin.on("data",data);process.stdin.once("end",end);process.stdin.once("error",reject);process.stdin.resume();});
 if(validateJsonSchemaSubset(schema.$defs.Frame,frame).length||(frame as {parent:number}).parent!==process.ppid||(frame as {nonce:string}).nonce!==nonce)throw Error("Exact held runtime parent frame required");
 const closed=()=>stop.abort(Error("Held runtime parent channel closed"));process.stdin.once("end",closed);process.stdin.once("error",closed);if(process.stdin.readableEnded||process.stdin.destroyed)closed();
 try{return await body((frame as {runtimeDigest:string}).runtimeDigest,stop.signal,(frame as {bindingDigest:string}).bindingDigest);}finally{process.stdin.off("end",closed);process.stdin.off("error",closed);process.stdin.pause();}
}

/** 🧬️ Verifies the physical clone and its pinned workspace dependency closure. */
export async function verifyHeldRuntimeCloneV1(origin:string,executionRoot:string,runtimeDigest:string,signal:AbortSignal,bindingDigest:string):Promise<void>{
 const receipt=join(dirname(executionRoot),"binding.json"),info=lstatSync(receipt,{bigint:true});if(!info.isFile()||info.isSymbolicLink()||info.size>8388608n||info.nlink!==1n)throw Error("Physical bounded binding receipt required");const fd=openSync(receipt,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)),bytes=Buffer.alloc(Number(info.size));try{const same=(row:typeof info)=>row.isFile()&&row.dev===info.dev&&row.ino===info.ino&&row.size===info.size&&row.mtimeNs===info.mtimeNs&&row.nlink===1n;if(!same(fstatSync(fd,{bigint:true})))throw Error("Exact binding receipt required");let offset=0;while(offset<bytes.length){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(!count)throw Error("Complete binding receipt required");offset+=count;}if(!same(fstatSync(fd,{bigint:true}))||!same(lstatSync(receipt,{bigint:true})))throw Error("Stable binding receipt required");}finally{closeSync(fd);}if(createHash("sha256").update(bytes).digest("hex")!==bindingDigest)throw Error("Authenticated binding receipt required");const bindingProjection=JSON.parse(bytes.toString("utf8"));
 const proof=await verifyCheckoutSnapshotV1(executionRoot,{strictLinks:true,bindingProjection,signal,onProgress:files=>{if(files%16384===0)process.stderr.write("[runtime:bound-proof] verified "+files+" files\n");}});if(!proof.ok||proof.digest!==runtimeDigest||proof.extra.length)throw Error("Bound runtime differs from its authenticated source");
 const {requireBoundedWorkspaceBindingPathsV1,requirePinnedWorkspaceBindingsV1}=await import("../🔗️dependencies/🟦️.ts");requireBoundedWorkspaceBindingPathsV1(origin,executionRoot,signal);requirePinnedWorkspaceBindingsV1(origin,executionRoot);
}

/** 🔏️ Reacquires both genuine source cuts and proves the locally bound runtime clone. */
export async function withHeldBoundRuntimePlaygroundV1<T>(executionRoot:string,argv:readonly string[],runtimeDigest:string,signal:AbortSignal,bindingDigest:string,parent:ScriptInvocation,body:(token:HeldRuntimeBootstrapV1,facts:Readonly<{origin:string;executionRoot:string}>)=>Promise<T>):Promise<T>{
 if(!heldRuntimePlaygroundRequestV1(argv)||!new RegExp(protocol.digestPattern,"u").test(runtimeDigest)||resolve(executionRoot)!==executionRoot||realpathSync(executionRoot)!==executionRoot||resolve(process.cwd())!==executionRoot||realpathSync(process.argv[1]??"")!==realpathSync(join(executionRoot,"📜️script.ts")))throw Error("Exact bound runtime execution required");
 const file=lstatSync(join(executionRoot,".snapshot.json"));if(!file.isFile()||file.isSymbolicLink()||file.size>65536)throw Error("Bound runtime receipt required");
 const receipt=JSON.parse(readFileSync(join(executionRoot,".snapshot.json"),"utf8")) as {origin?:unknown};if(typeof receipt.origin!=="string"||!isAbsolute(receipt.origin)||resolve(receipt.origin)!==receipt.origin)throw Error("Bound runtime origin required");
 const origin=receipt.origin,sourceDigest=rootDevPlaygroundRequestV1(argv)!.sourceCutDigest!,runtimeId=checkoutSnapshotIdV1(runtimeDigest),sourceId=checkoutSnapshotIdV1(sourceDigest);
 requireIssuedScriptInvocationV1(parent);const authority=readNativeCallerAuthorityV1(parent.capabilities),caller=authority.original,request=JSON.stringify(["repo",...argv]);if(authority.role!=="build-orchestration"||authority.repositoryRoot!==origin||authority.originalRoot!==origin||authority.codeRoot!==join(checkoutSnapshotBaseV1(origin),runtimeId)||!("arguments" in caller)||caller.buildMode!=="prototype"||JSON.stringify(caller.arguments)!==request||JSON.stringify(caller.selection)!==request||!caller.launches?.some(launch=>JSON.stringify(launch)===request))throw Error("Exact issued parent runtime caller required");
 return withExistingCheckoutSnapshotV1(origin,join(checkoutSnapshotBaseV1(origin),runtimeId),signal,async runtime=>withExistingCheckoutSnapshotV1(origin,join(checkoutSnapshotBaseV1(origin),sourceId),signal,async source=>{
  if(runtime.digest!==runtimeDigest||source.digest!==sourceDigest)throw Error("Exact bound runtime and product receipts required");
  await verifyHeldRuntimeCloneV1(origin,executionRoot,runtimeDigest,signal,bindingDigest);
  const token=Object.freeze({}) as HeldRuntimeBootstrapV1,scope=Object.freeze({origin,executionRoot,runtimeDigest,sourceDigest,argv:Object.freeze([...argv]),signal});held.set(token,scope);try{return await body(token,Object.freeze({origin,executionRoot}));}finally{held.delete(token);}
 }));
}

/** 🔏️ Proves an exec child's bound runtime and its exact issued parent selection. */
export async function withHeldBoundRuntimeExecV1<T>(executionRoot:string,argv:readonly string[],runtimeDigest:string,signal:AbortSignal,bindingDigest:string,parent:ScriptInvocation,environment:NodeJS.ProcessEnv,body:(token:HeldRuntimeBootstrapV1,facts:Readonly<{origin:string;executionRoot:string}>)=>Promise<T>):Promise<T>{
 if(!await heldRuntimeExecRequestV1(argv,environment)||!new RegExp(protocol.digestPattern,"u").test(runtimeDigest)||resolve(executionRoot)!==executionRoot||realpathSync(executionRoot)!==executionRoot||resolve(process.cwd())!==executionRoot||realpathSync(process.argv[1]??"")!==realpathSync(join(executionRoot,"📜️script.ts")))throw Error("Exact bound runtime exec required");
 const path=join(executionRoot,".snapshot.json"),file=lstatSync(path);if(!file.isFile()||file.isSymbolicLink()||file.size>65536)throw Error("Bound runtime receipt required");
 const receipt=JSON.parse(readFileSync(path,"utf8")) as {origin?:unknown};if(typeof receipt.origin!=="string"||!isAbsolute(receipt.origin)||resolve(receipt.origin)!==receipt.origin)throw Error("Bound runtime origin required");
 const origin=receipt.origin,runtimeId=checkoutSnapshotIdV1(runtimeDigest),runtimeRoot=join(checkoutSnapshotBaseV1(origin),runtimeId),{parseBuildInvocationV1}=await import("../../../../🏗️build/🧭️invocation/🟦️.ts"),selected=parseBuildInvocationV1(argv.slice(1),environment),request=comparableExecV1(["repo",...selected.args]);
 requireIssuedScriptInvocationV1(parent);const authority=readNativeCallerAuthorityV1(parent.capabilities),caller=authority.original;if(authority.role!=="build-orchestration"||authority.repositoryRoot!==origin||authority.originalRoot!==origin||authority.codeRoot!==runtimeRoot||!("arguments" in caller)||caller.tool!==selected.tool||environment.SEMIO_BUILD_MODE!==undefined&&caller.buildMode!==environment.SEMIO_BUILD_MODE||comparableExecV1(caller.arguments)!==request||comparableExecV1(caller.selection)!==request||!caller.launches?.some(launch=>comparableExecV1(launch)===request))throw Error("Exact issued parent runtime exec required");
 return withExistingCheckoutSnapshotV1(origin,runtimeRoot,signal,async runtime=>{
  if(runtime.digest!==runtimeDigest)throw Error("Exact bound runtime receipt required");
  await verifyHeldRuntimeCloneV1(origin,executionRoot,runtimeDigest,signal,bindingDigest);
  const token=Object.freeze({}) as HeldRuntimeBootstrapV1,scope=Object.freeze({origin,executionRoot,runtimeDigest,argv:Object.freeze([...argv]),signal,exec:Object.freeze({tool:selected.tool,request:Object.freeze(["repo",...selected.args]),bound:true,...environment.SEMIO_BUILD_MODE===undefined?{}:{mode:environment.SEMIO_BUILD_MODE}})});held.set(token,scope);try{return await body(token,Object.freeze({origin,executionRoot}));}finally{held.delete(token);}
 });
}

/** 🪪️ Binds the held owner to the exact freshly issued caller for its live callback. */
export async function withHeldRuntimeBootstrapInvocationV1<T>(token:HeldRuntimeBootstrapV1,invocation:ScriptInvocation,body:()=>Promise<T>):Promise<T>{
 const scope=held.get(token);if(!scope||scope.signal.aborted||issued.has(invocation))throw Error("Live held runtime bootstrap required");requireIssuedScriptInvocationV1(invocation);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),caller=authority.original;
 const request=scope.exec?comparableExecV1(scope.exec.request):JSON.stringify(["repo",...scope.argv]),compare=scope.exec?comparableExecV1:JSON.stringify;
 if(authority.role!=="build-orchestration"||authority.repositoryRoot!==scope.origin||authority.originalRoot!==scope.origin||authority.codeRoot!==scope.executionRoot||!("arguments" in caller)||(scope.exec?(caller.tool!==scope.exec.tool||scope.exec.mode!==undefined&&caller.buildMode!==scope.exec.mode):caller.buildMode!=="prototype")||compare(caller.arguments)!==request||compare(caller.selection)!==request||!caller.launches?.some(launch=>compare(launch)===request))throw Error("Exact issued held runtime caller required");
 issued.set(invocation,scope);try{return await body();}finally{issued.delete(invocation);}
}

/** 🔐️ Answers only the live exact held bootstrap for this issued caller. */
export function requireHeldRuntimeBootstrapV1(invocation:ScriptInvocation,executionRoot:string,workspace:string,argv:readonly string[]):boolean{
 const scope=issued.get(invocation);if(!scope)return false;requireIssuedScriptInvocationV1(invocation);if(scope.signal.aborted||scope.executionRoot!==resolve(executionRoot)||scope.origin!==resolve(workspace)||JSON.stringify(scope.argv)!==JSON.stringify(argv))throw Error("Exact live held runtime bootstrap required");return true;
}

/** 🎛️ Returns the facts of an actually held bound exec caller, if this is one. */
export function heldRuntimeExecInvocationV1(invocation:ScriptInvocation):Readonly<{origin:string;executionRoot:string;runtimeDigest:string;request:readonly string[]}>|undefined{
 const scope=issued.get(invocation);if(!scope?.exec?.bound)return undefined;requireIssuedScriptInvocationV1(invocation);if(scope.signal.aborted)throw Error("Live bound repository exec required");return Object.freeze({origin:scope.origin,executionRoot:scope.executionRoot,runtimeDigest:scope.runtimeDigest,request:scope.exec.request});
}

/** 🪟️ Holds a verified, locally bound runtime clone under the already-issued parent control. */
export async function withHeldRuntimeBoundCloneV1(invocation:ScriptInvocation,control:ResourceLeaseControl,executionRoot:string,workspace:string,argv:readonly string[]):Promise<void>{
 if(!requireHeldRuntimeBootstrapV1(invocation,executionRoot,workspace,argv))throw Error("Live held runtime bootstrap required");
 requireIssuedResourceControlInvocationV1(control,invocation);const scope=issued.get(invocation)!;
 const check=()=>{requireIssuedResourceControlInvocationV1(control,invocation);if(!requireHeldRuntimeBootstrapV1(invocation,scope.executionRoot,scope.origin,scope.argv)||issued.get(invocation)!==scope)throw Error("Live held runtime bootstrap required");};
 await launchHeldRuntimeBoundCloneV1(control,scope,scope.argv,{...scriptInvocationEnvironment(invocation,process.env),...scope.exec?{SEMIO_BUILD_MODE:readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode}:{}},{stdout:process.stdout,stderr:process.stderr},check);
}

/** 🧰️ Launches only a checked component request beneath its issued Semio MCP launcher and held checkout. */
export async function launchHeldMcpComponentModelV1(invocation:ScriptInvocation,control:ResourceLeaseControl,checkout:import("../../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/mcp-checkout.ts").HeldMcpCheckoutV1,selected:Awaited<ReturnType<typeof import("../../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/🚀️child/📜️contract/🛂️selection.ts").resolveHeldMcpModelRequestV1>>):Promise<void>{
 const [{requireHeldMcpCheckoutV1},{parseMcpModelReceiverFrameV1}]=await Promise.all([import("../../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/mcp-checkout.ts"),import("../../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/🚀️child/📜️contract/🟦️.ts")]);
 const cut=requireHeldMcpCheckoutV1(checkout,invocation,control),authority=readNativeCallerAuthorityV1(invocation.capabilities),caller=authority.original;
 if(authority.role!=="build-orchestration"||!("arguments" in caller)||JSON.stringify(caller.arguments.slice(0,5))!==JSON.stringify(["repo","dev","mcp","stdio","os"]))throw Error("Original Semio MCP launcher required");
 const catalogPath=relative(cut.sourceRoot,selected.catalog.catalogRoot).split(sep).join("/");
 const text=JSON.stringify({version:1,catalogPath,request:selected.request});
 const frame=parseMcpModelReceiverFrameV1(text);
 if(frame.request.sourceDigest!==cut.sourceDigest||frame.request.mode!==cut.mode||frame.request.catalogDigest!==selected.catalog.digest||selected.catalog.root!==cut.sourceRoot||frame.request.pluginId!==selected.catalog.pluginId||frame.request.cratePath!==selected.catalog.cratePath||frame.request.packageName!==selected.catalog.packageName)throw Error("Exact held MCP publisher and request required");
 const scope={origin:cut.workspace,executionRoot:cut.sourceRoot,runtimeDigest:cut.sourceDigest};
 const check=()=>{const actual=requireHeldMcpCheckoutV1(checkout,invocation,control);if(actual.sourceRoot!==cut.sourceRoot||actual.sourceDigest!==cut.sourceDigest)throw Error("Live MCP model checkout required");};
 const env=scriptInvocationEnvironment(invocation,{...process.env,SEMIO_BUILD_MODE:cut.mode,CARGO_NET_OFFLINE:String(authority.network.offline)});
 await launchHeldRuntimeBoundCloneV1(control,scope,["semio-mcp-model-v1",text],env,{stdout:process.stderr,stderr:process.stderr},check);
}

/** 🚀️ Launches the bound clone only for its currently issued held scope. */
async function launchHeldRuntimeBoundCloneV1(control:ResourceLeaseControl,scope:Pick<Held,"origin"|"executionRoot"|"runtimeDigest">,argv:readonly string[],env:NodeJS.ProcessEnv,sinks:OwnedCommandChannelSinksV1,check:()=>void):Promise<void>{
 check();
 const proof=await requireCheckoutSnapshotRootV1(scope.executionRoot,scope.origin);if(proof.digest!==scope.runtimeDigest)throw Error("Exact held runtime receipt required");
 const [{withShortLandSourceOverlayV1},{materializePlaygroundSourceOverlayV1}]=await Promise.all([import("../🪟️overlay/📏️short/🟦️.ts"),import("../🪟️overlay/🟦️.ts")]);
 await withShortLandSourceOverlayV1(scope.origin,scope.executionRoot,{bytes:proof.bytes,files:proof.files},control,async root=>{
  const inventory:import("../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts").LandBindingMutationV1[]=[];
  await materializePlaygroundSourceOverlayV1(scope.origin,scope.executionRoot,scope.runtimeDigest,root,control,inventory);
  inventory.sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));if(inventory.some((entry,index)=>index>0&&entry.path===inventory[index-1]!.path))throw Error("Unique binding paths required");const bytes=Buffer.from(JSON.stringify(inventory));if(bytes.length>8388608)throw Error("Bounded binding receipt required");const receipt=join(dirname(root),"binding.json");writeFileSync(receipt,bytes,{flag:"wx",mode:0o400});chmodSync(receipt,0o400);const bindingDigest=createHash("sha256").update(bytes).digest("hex");
  check();
  const identity=lstatSync(root,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Physical bound runtime required");
  const result=await withOwnedResidentCommandChannelV1(process.execPath,[join(root,"📜️script.ts"),protocol.childFlag,...argv],root,{control,env,output:{maximumBytes:65536,maximumLines:512},sinks},async channel=>{
   const line=await readOwnedCommandChannelLineV1(channel);if(line===null||Buffer.byteLength(line)>1024)throw Error("Bound runtime child hello required");
   const hello=JSON.parse(line) as {pid:number;nonce:string};if(validateJsonSchemaSubset(schema.$defs.Hello,hello).length||hello.pid!==channel.pid)throw Error("Exact bound runtime child hello required");
   check();const now=lstatSync(root,{bigint:true});if(!now.isDirectory()||now.isSymbolicLink()||now.dev!==identity.dev||now.ino!==identity.ino)throw Error("Held bound runtime identity changed");
   const frame={version:1,kind:"held-runtime",parent:process.pid,nonce:hello.nonce,runtimeDigest:scope.runtimeDigest,bindingDigest};if(validateJsonSchemaSubset(schema.$defs.Frame,frame).length)throw Error("Closed bound runtime frame required");await streamOwnedCommandChannelV1(channel,sinks);await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});
  });
  if(result.value.status!==0)throw Error("Bound runtime child failed: "+String(result.value.status??result.value.signal));
  check();
 });
}
