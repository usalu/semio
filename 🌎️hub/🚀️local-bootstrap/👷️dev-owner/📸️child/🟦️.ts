import {isAbsolute,join,relative,resolve} from "node:path";
import {realpath} from "node:fs/promises";
import {readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {observePhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {visitCheckoutSnapshotRowLinesV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import snapshotSchema from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import {recheckRetainedPlaygroundPreparationOverlayV1,type PlaygroundSourceCutV1,type PlaygroundSourceOverlayV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {readNativeCallerAuthorityV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {rootDevHubRequestV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️hub-request/🟦️.ts";
import {rootDevProcessMatrixLaunchV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
import schema from "./🧬️schema.json" with {type:"json"};

export type HubChildFrameV1=Readonly<{version:1;parent:number;nonce:string;workspace:string;overlay:string;digest:string;args:string[];matrix?:Readonly<{version:1;artifactDirectory:string}>}>;
/** 📸️ Hands a freshly held cut to the same exact-digest child used for retained cuts. */
export async function withFreshRetainedHubChildV1<T>(args:readonly string[],digest:string,run:(args:string[])=>Promise<T>):Promise<T>{
 const request=rootDevHubRequestV1(["dev","hub",...args]);
 if(!request?.sourceCut||request.sourceCutDigest!==undefined||args.at(-1)!=="--source-cut"||!/^[a-f0-9]{64}$/u.test(digest))throw Error("Fresh retained Hub request and exact digest required");
 const child=[...args.slice(0,-1),"--source-cut="+digest],selected=rootDevHubRequestV1(["dev","hub",...child]);
 if(!selected||selected.sourceCutDigest!==digest||selected.url!==request.url||selected.packages!==request.packages)throw Error("Fresh retained Hub request changed");
 return run(child);
}
/** 🪪️ Admits the exact parent, source and private Hub request. */
export function admitHubChildFrameV1(value:unknown,expected:Readonly<{parent:number;nonce:string;workspace:string;overlay:string}>):HubChildFrameV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Invalid retained Hub child frame");
 const frame=value as HubChildFrameV1,request=rootDevHubRequestV1(["dev","hub",...frame.args]);
 if(frame.parent!==expected.parent||frame.nonce!==expected.nonce||!isAbsolute(frame.workspace)||!isAbsolute(frame.overlay)||resolve(frame.workspace)!==resolve(expected.workspace)||resolve(frame.overlay)!==resolve(expected.overlay)||resolve(frame.workspace)===resolve(frame.overlay)||!request?.sourceCut||request.sourceCutDigest!==frame.digest||!request.url)throw Error("Retained Hub child authority mismatch");
 return frame;
}

/** 🛂️ Admits only the issued matrix request and its exact retained Hub and browser descendants. */
export function admitRetainedProcessMatrixFrameV1(frame:HubChildFrameV1,invocation:ScriptInvocation):Readonly<{hub:string;sourceDigest:string;artifactDirectory:string}>{
 if(!frame.matrix||!isAbsolute(frame.matrix.artifactDirectory)||resolve(frame.matrix.artifactDirectory)!==frame.matrix.artifactDirectory)throw Error("Exact matrix artifact grant required");
 const envelope=readIssuedScriptProcessEnvelopeV1(invocation),authority=readNativeCallerAuthorityV1(envelope.capabilities);
 if(authority.role!=="build-orchestration"||resolve(authority.originalRoot)!==resolve(frame.workspace))throw Error("Original matrix workspace authority required");
 const original=authority.original as Parameters<typeof rootDevProcessMatrixLaunchV1>[2];
 const launch=rootDevProcessMatrixLaunchV1(frame.workspace,original.arguments.slice(1),original);
 if(launch.digest!==frame.digest||launch.artifactDirectory!==frame.matrix.artifactDirectory||JSON.stringify(launch.hubArgs)!==JSON.stringify(frame.args))throw Error("Exact retained matrix child request required");
 const request=rootDevHubRequestV1(["dev","hub",...launch.hubArgs]);
 if(!request?.url)throw Error("Exact retained Process Hub request required");
 return Object.freeze({hub:request.url,sourceDigest:launch.digest,artifactDirectory:launch.artifactDirectory});
}

/** 🧭️ Runs a retained Hub with its matching broker under the live owner's held cut. */
export function withRetainedHubChildV1(workspace:string,invocation:ScriptInvocation,args:string[],digest:string):Promise<void>{return runRetainedHubChildV1(workspace,invocation,args,digest);}

/** 🤝️ Runs the fixed Process matrix only under its exact issued descendant grants. */
export function withRetainedProcessMatrixChildV1(workspace:string,invocation:ScriptInvocation,args:string[],digest:string,artifactDirectory:string):Promise<void>{
 const matrix=Object.freeze({version:1 as const,artifactDirectory});
 admitRetainedProcessMatrixFrameV1({version:1,parent:process.pid,nonce:"0".repeat(64),workspace,overlay:resolve(workspace,".matrix-pending"),digest,args,matrix},invocation);
 return runRetainedHubChildV1(workspace,invocation,args,digest,matrix);
}

/** 🔏️ Selects the fixed child entry only from the actual retained overlay and its held source receipt. */
async function verifyRetainedHubEntryImagesV1(facts:Readonly<{sourceRoot:string;sourceDigest:string;overlayRoot:string}>,control:ResourceLeaseControl):Promise<string>{
 const policy=schema.$defs.EntryPolicy.const;let expected:string|undefined;
 const observed=await visitCheckoutSnapshotRowLinesV1(facts.sourceRoot,snapshotSchema.definitions.ReusePolicy.const.maximumRowsBytes,control.signal,line=>{const parts=line.split("\t");if(parts[1]!==policy.path)return;if(expected!==undefined||parts[0]!=="f"||parts.length!==4||!/^[a-f0-9]{64}$/u.test(parts[2]!))throw Error("Exact retained Hub entry receipt required");expected=parts[2];});
 if(observed.digest!==facts.sourceDigest||!expected)throw Error("Exact retained Hub entry receipt required");
 const parts=policy.path.split("/"),relativeEntry=join(...parts),bounded={maxBytes:policy.maximumBytes,maxWork:policy.maximumWork,chunkBytes:policy.chunkBytes,cancelled:()=>control.signal.aborted,remainingMs:()=>control.remainingMilliseconds()??Number.MAX_SAFE_INTEGER,onProgress:()=>{}};
 for(const root of [facts.sourceRoot,facts.overlayRoot]){const entry=join(root,...parts);if(relative(await realpath(root),await realpath(entry))!==relativeEntry||(await observePhysicalFileV1(entry,bounded)).sha256!==expected)throw Error("Retained Hub child entry changed");}
 return join(facts.overlayRoot,...parts);
}

/** 🔏️ Selects the fixed child entry only from the actual retained overlay and its held source receipt. */
export async function requireRetainedHubChildEntryV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl):Promise<string>{
 const facts=await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control),entry=await verifyRetainedHubEntryImagesV1(facts,control);
 await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);return entry;
}

async function runRetainedHubChildV1(workspace:string,invocation:ScriptInvocation,args:string[],digest:string,matrix?:HubChildFrameV1["matrix"]):Promise<void>{
 const {withRetainedSourceCutPreparationOverlayV1,recheckRetainedPlaygroundPreparationOverlayV1,readPlaygroundChildHelloV1,playgroundChildEnvironmentV1}=await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts");
 const {scriptInvocationEnvironment}=await import("@semio-tech/process/routing");
 const {withOwnedResidentCommandChannelV1,streamOwnedCommandChannelV1,writeOwnedCommandChannelV1}=await import("@semio-tech/process/execution");
 await withRetainedSourceCutPreparationOverlayV1(workspace,invocation,["dev","hub",...args],digest,async(cut,overlay,control)=>{
  const entry=await requireRetainedHubChildEntryV1(invocation,cut,overlay,control);
  const sinks={stdout:process.stdout,stderr:process.stderr},env={...playgroundChildEnvironmentV1(scriptInvocationEnvironment(invocation,process.env),overlay.root,workspace),SEMIO_RETAINED_HUB_CHILD:"1"};
  const result=await withOwnedResidentCommandChannelV1(process.execPath,[entry],overlay.root,{control,env,sinks,output:{maximumBytes:65536,maximumLines:512}},async channel=>{
   const hello=await readPlaygroundChildHelloV1(channel,control,process.stderr);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);
   const frame=admitHubChildFrameV1({version:1,parent:process.pid,nonce:hello.nonce,workspace,overlay:overlay.root,digest,args,...matrix===undefined?{}:{matrix}},{parent:process.pid,nonce:hello.nonce,workspace,overlay:overlay.root});
   if(matrix)admitRetainedProcessMatrixFrameV1(frame,invocation);
   await streamOwnedCommandChannelV1(channel,sinks);await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});
  });
  if(result.value.status!==0||result.value.signal!==null)throw Error("Retained Hub child failed: "+String(result.value.signal??result.value.status));
 });
}
