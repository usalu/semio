import {isAbsolute,join,resolve} from "node:path";
import {open,lstat} from "node:fs/promises";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

type Input=Readonly<{version:1;sourceDigest:string;sourceRoot:string;provenance:string;provenanceSha256:string;componentSha256:string;bridgeSha256:string;sourcePins:readonly Readonly<{path:string;sha256:string}>[]}>;
/** 🪪️ Admits bounded data for a retained BIM guest without accepting executable paths. */
export function readRetainedGuestInputV1(value:unknown):Input{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed retained guest input required");const row=value as Input;
 if(!isAbsolute(row.sourceRoot)||resolve(row.sourceRoot)!==row.sourceRoot||!isAbsolute(row.provenance)||resolve(row.provenance)!==row.provenance)throw Error("Canonical absolute paths required");
 const seen=new Set<string>();for(const pin of row.sourcePins){if(pin.path.includes("\\")||pin.path.includes(":")||pin.path.split("/").some(part=>!part||part==="."||part==="..")||seen.has(pin.path))throw Error("Unique relative source pins required");seen.add(pin.path);}return row;
}
/** 📏️ Reads a physical file within an explicit byte and cancellation bound. */
export async function readBoundedGuestFileV1(path:string,maximum:number,signal?:AbortSignal):Promise<Buffer>{
 signal?.throwIfAborted();const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.size>BigInt(maximum))throw Error("Bounded physical guest input required");const file=await open(path,"r");try{const initial=await file.stat({bigint:true});if(initial.dev!==before.dev||initial.ino!==before.ino||initial.size!==before.size)throw Error("Guest input changed");const bytes=Buffer.alloc(Number(initial.size));for(let at=0;at<bytes.length;){signal?.throwIfAborted();const row=await file.read(bytes,at,Math.min(65536,bytes.length-at),at);if(!row.bytesRead)throw Error("Guest input shortened");at+=row.bytesRead;}const after=await file.stat({bigint:true});signal?.throwIfAborted();if(after.size!==initial.size||after.mtimeNs!==initial.mtimeNs||after.ctimeNs!==initial.ctimeNs)throw Error("Guest input changed");return bytes;}finally{await file.close();}
}
/** ✅️ Requires the complete editor and viewer lifecycle result. */
export function readRetainedGuestResultV1(value:any,component:string,bridge:string):any{
 const expected=["s.bim.model@1/*#editor","s.bim.model@1/*#viewer"];if(value?.version!==1||value.kind!=="bim-local-guest-result"||value.componentSha256!==component||value.bridgeSha256!==bridge||value.admission?.retained!==true||!Number.isSafeInteger(value.admission.reservedMegabytes)||value.admission.reservedMegabytes<2048||value.result?.stockReturned!==true||JSON.stringify(value.result.applicationIds)!==JSON.stringify(expected))throw Error("Both guest lifecycles and stock returns required");return value;
}
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),normalize=(value:string)=>value.replaceAll("\\","/");
/** 🔎️ Binds the exact compiler output and pinned source inputs to the retained cut. */
export async function verifyRetainedGuestProvenanceV1(input:Input,native:any,signal?:AbortSignal):Promise<void>{
 if(native.schema!=="semio.cargo.provenance-receipt/v1"||native.cwd!==input.sourceRoot||native.status!==0)throw Error("Retained compiler provenance required");
 const seen=new Map(input.sourcePins.map(row=>[row.path,new Set<string>()]));let matches=0;
 for(const unit of native.units){const message=unit.message;if(message.reason==="compiler-artifact"&&message.target?.name==="semio_hub_bim_component"){const outputs=new Set((message.filenames??[]).map(normalize).filter((file:string)=>file.includes("/wasm32-wasip2/")&&file.endsWith("/semio_hub_bim_component.wasm")));for(const artifact of unit.artifacts??[]){const path=native.strings[artifact.path]??artifact.path;if(typeof path==="string"&&outputs.has(normalize(path))&&artifact.sha256===input.componentSha256&&(artifact.stagedSha256===undefined||artifact.stagedSha256===input.componentSha256))matches++;}}
  if(!(message.filenames??[]).some((file:string)=>normalize(file).includes("/wasm32-wasip2/")))continue;for(const index of unit.inputs){const [path,kind,sha]=native.inputs[index];if((native.strings[kind]??kind)!=="file")continue;const absolute=normalize(native.strings[path]??path),root=normalize(input.sourceRoot),suffix=absolute.split(/\/s\/bim-[^/]+\//u)[1]??(absolute.startsWith(root+"/")?absolute.slice(root.length+1):"");seen.get(suffix)?.add(sha);}}
 if(matches!==1)throw Error("One exact compiled BIM component required");for(const pin of input.sourcePins){const hashes=seen.get(pin.path)!;if(hashes.size!==1||!hashes.has(pin.sha256)||hash(await readBoundedGuestFileV1(join(input.sourceRoot,pin.path),8388608,signal))!==pin.sha256)throw Error("Exact compiler source pin required");}
}
/** 🎯️ Runs only the declared held BIM guest under repository artifact custody. */
export async function runRetainedBimGuestV1(workspace:string,invocation:any,control:any,input:Input):Promise<void>{
 const load=(path:string)=>import(pathToFileURL(join(workspace,path)).href),source=await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),storage=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),artifacts=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts"),processApi=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts"),paths=await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts");
 const provenance=await readBoundedGuestFileV1(input.provenance,16777216,control.signal);if(hash(provenance)!==input.provenanceSha256)throw Error("Compiler provenance hash mismatch");const native=JSON.parse(provenance.toString());
 await source.withExistingCheckoutSnapshotV1(workspace,input.sourceRoot,control.signal,async(snapshot:any)=>{
  if(snapshot.origin!==resolve(workspace)||snapshot.root!==input.sourceRoot||snapshot.digest!==input.sourceDigest)throw Error("Exact retained source required");control.signal.throwIfAborted();await verifyRetainedGuestProvenanceV1(input,native,control.signal);
  const module=join(paths.browserProductRootsV1(workspace,"prototype",{version:1,sourceDigest:input.sourceDigest}).modules,"🏬️bim"),vendor=join(module,"../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim");
  const requests=[{version:1,path:module,owner:"🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser",maximumBytes:536870912,maximumFiles:128},{version:1,path:vendor,owner:"browser-support:preview2",maximumBytes:16777216,maximumFiles:128}];
  const answer=await storage.withExistingRepositoryCacheStoreV1(workspace,"products",invocation,control,async(store:any,phase:any)=>{
   const consume=async(at:number,scope:any[]):Promise<string>=>{if(at===requests.length){const output=await processApi.captureOwnedCommandV1("repo",["capacity","run","--memory=2048","--cpu=1","--jobs=1","--","repo","tools","exec","--light","node","--","--experimental-wasm-jspi","--experimental-transform-types","--v8-pool-size=1",join(import.meta.dirname,"🟦️.mjs"),input.sourceRoot,module,input.componentSha256,input.bridgeSha256],workspace,{control:scope[scope.length-1].control,output:{maximumBytes:131072,maximumLines:1024}});for(const row of scope)await row.recheck();return output;}
    return artifacts.withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:scope.length?scope[scope.length-1].control:phase,request:requests[at]},(reader:any)=>artifacts.withRepositoryArtifactTaskV1(reader,invocation,(row:any)=>consume(at+1,[...scope,row])));};return consume(0,[]);
  });
  if(answer===undefined)throw Error("Existing products store required");const lines=answer.split("\n").filter((line:string)=>line.includes("\"kind\":\"bim-local-guest-result\""));if(lines.length!==1)throw Error("One completed local guest result required");const result=readRetainedGuestResultV1(JSON.parse(lines[0]),input.componentSha256,input.bridgeSha256);control.signal.throwIfAborted();console.log(JSON.stringify({...result,sourceDigest:input.sourceDigest,provenanceSha256:input.provenanceSha256}));
 });
}
