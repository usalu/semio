import {createHash,randomBytes} from "node:crypto";
import {createReadStream,lstatSync} from "node:fs";
import {realpath} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";
import {receiveScriptProcessInvocation,requireIssuedScriptInvocationDescendantV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {checkoutSnapshotBaseOfV1,checkoutSnapshotIdV1,withExistingCheckoutSnapshotV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {admitHubChildFrameV1,admitRetainedProcessMatrixFrameV1,type HubChildFrameV1} from "../🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

declare const custodyBrand:unique symbol;
/** 🪪️ Opaque custody borrowed only during one authenticated retained child callback. */
export type RetainedHubChildCustodyV1=Readonly<{readonly [custodyBrand]:true}>;
/** 📸️ Immutable physical coordinates of the held source and verified child overlay. */
export type RetainedHubChildFactsV1=Readonly<{workspace:string;overlay:string;sourceRoot:string;digest:string}>;
type Scope=Readonly<{invocation:ScriptInvocation;facts:RetainedHubChildFactsV1;dev:bigint;ino:bigint}>;

/** 🗝️ Creates one private issuance owner and exposes only its verifier and secret-guarded loan. */
function createRetainedHubChildCustodyRegistryV1(owner:object){
 const scopes=new WeakMap<object,Scope>();
 return Object.freeze({
  require(custody:RetainedHubChildCustodyV1,invocation:ScriptInvocation):RetainedHubChildFactsV1{
   const scope=scopes.get(custody);if(!scope)throw Error("Live retained Hub child custody required");
   requireIssuedScriptInvocationDescendantV1(scope.invocation,invocation);const current=lstatSync(scope.facts.overlay,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==scope.dev||current.ino!==scope.ino)throw Error("Original retained Hub overlay changed");return scope.facts;
  },
  async lend<T>(key:object,invocation:ScriptInvocation,facts:RetainedHubChildFactsV1,consume:(custody:RetainedHubChildCustodyV1)=>Promise<T>):Promise<T>{
   if(key!==owner)throw Error("Actual retained child custody issuer required");
   requireIssuedScriptInvocationDescendantV1(invocation,invocation);
   const root=lstatSync(facts.overlay,{bigint:true});if(!root.isDirectory()||root.isSymbolicLink())throw Error("Physical retained Hub overlay required");const custody=Object.freeze({}) as RetainedHubChildCustodyV1;scopes.set(custody,Object.freeze({invocation,facts:Object.freeze({...facts}),dev:root.dev,ino:root.ino}));
   try{return await consume(custody);}finally{scopes.delete(custody);}
  }
 });
}
const custodyOwner=Object.freeze({}),custodyKey=Symbol.for("semio.retainedHubChildCustody.v1"),holder=globalThis as unknown as Record<symbol,unknown>;
if(!Object.hasOwn(holder,custodyKey))Object.defineProperty(holder,custodyKey,{value:createRetainedHubChildCustodyRegistryV1(custodyOwner),writable:false,configurable:false});
const custodyRegistry=holder[custodyKey] as ReturnType<typeof createRetainedHubChildCustodyRegistryV1>;

/** 🔐️ Reads custody only under the original issued invocation or its live signal descendant. */
export function requireRetainedHubChildCustodyV1(custody:RetainedHubChildCustodyV1,invocation:ScriptInvocation):RetainedHubChildFactsV1{
 return custodyRegistry.require(custody,invocation);
}

/** 🧷️ Lends an opaque handle only while the caller remains inside the held checkout scope. */
async function lendRetainedHubChildCustodyV1<T>(invocation:ScriptInvocation,facts:RetainedHubChildFactsV1,consume:(custody:RetainedHubChildCustodyV1)=>Promise<T>):Promise<T>{
 return custodyRegistry.lend(custodyOwner,invocation,facts,consume);
}

/** 🤝️ Receives the actual parent challenge, validates the held cut and lends custody only inside the issued child. */
export async function withRetainedHubChildCustodyV1<T>(consume:(frame:HubChildFrameV1,invocation:ScriptInvocation,custody:RetainedHubChildCustodyV1|undefined)=>Promise<T>):Promise<T>{
 if(typeof consume!=="function")throw Error("Actual retained child consumer required");
 const nonce=randomBytes(32).toString("hex");process.stdout.write(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce})+"\n");
 const line=await new Promise<string>((yes,no)=>{let text="";const data=(chunk:Buffer)=>{text+=chunk.toString("utf8");if(Buffer.byteLength(text)>65536){cleanup();no(Error("Retained Hub frame too large"));return;}const end=text.indexOf("\n");if(end>=0){cleanup();yes(text.slice(0,end));}};const stop=()=>{cleanup();no(Error("Retained Hub parent closed"));};const cleanup=()=>{process.stdin.off("data",data);process.stdin.off("end",stop);process.stdin.pause();};process.stdin.on("data",data);process.stdin.once("end",stop);process.stdin.resume();});
 const overlay=await realpath(process.cwd()),workspace=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 if(!workspace||resolve(process.cwd())!==overlay)throw Error("Retained Hub execution root required");
 const frame=admitHubChildFrameV1(JSON.parse(line),{parent:process.ppid,nonce,workspace,overlay});
 const hash=createHash("sha256");for await(const chunk of createReadStream(join(overlay,".snapshot.rows")))hash.update(chunk);if(hash.digest("hex")!==frame.digest)throw Error("Retained Hub overlay receipt changed");
 return receiveScriptProcessInvocation(process.env,async invocation=>{
  if(!frame.matrix)return consume(frame,invocation,undefined);
  admitRetainedProcessMatrixFrameV1(frame,invocation);
  const id=checkoutSnapshotIdV1(frame.digest),sourceRoot=join(checkoutSnapshotBaseOfV1(workspace,id),id);
  return withExistingCheckoutSnapshotV1(workspace,sourceRoot,invocation.control.signal,async snapshot=>{
   const facts={workspace:resolve(workspace),overlay,sourceRoot:snapshot.root,digest:snapshot.digest};
   if(snapshot.digest!==frame.digest||validateJsonSchemaSubset(schema,facts).length||![facts.workspace,facts.overlay,facts.sourceRoot].every(isAbsolute)||facts.overlay===facts.sourceRoot)throw Error("Exact retained child source and overlay required");
   return lendRetainedHubChildCustodyV1(invocation,Object.freeze(facts),custody=>consume(frame,invocation,custody));
  });
 });
}
