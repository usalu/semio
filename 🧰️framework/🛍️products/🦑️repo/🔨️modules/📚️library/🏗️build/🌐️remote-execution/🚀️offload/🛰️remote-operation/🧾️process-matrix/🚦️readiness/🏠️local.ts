import {lstatSync,readFileSync} from "node:fs";
import {mkdir,rename,writeFile,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {randomBytes} from "node:crypto";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {requireIssuedResourceControlInvocationV1,withContainedIssuedResourceControlV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {requireRepositoryPartitionFitsHostV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {requireExistingRepositoryCompilerV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts";
import {toolRowV1,verifyToolV1} from "../../../../../🧰️tool-setup/🟦️.ts";
import {systemToolContextV1} from "../../../../../🧰️tool-setup/⌨️command/🟦️.ts";
import {readyDiskGuardV1,readyFilesystemFactsV1} from "../../../../🛰️sidecar/🚦️ready/🟦️.ts";
import {createFleetRegistryV1,fleetIdentityDirectoryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1} from "../../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {fleetStoreRootV1} from "../../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {PROCESS_MATRIX_READINESS_LABEL_V1,PROCESS_MATRIX_READINESS_MAX_AGE_MS_V1,processMatrixReadinessTextV1,verifyProcessMatrixReadinessV1,type ProcessMatrixReadinessFactsV1} from "./🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import {captureProcessReadinessSourceV1,requireProcessReadinessSourceV1} from "./📸️source.ts";

const receiptPath=(root:string)=>machinePathV1(root,".cache","f","process-matrix-ready.json");
function volumes(root:string):ProcessMatrixReadinessFactsV1["volumes"]{
 return (["workspace","dependencies","products","rust","tools"] as const).map(role=>{if(role!=="workspace")requireRepositoryPartitionFitsHostV1(root,role);const path=role==="workspace"?root:repositoryCachePartitionRootDataV1(root,role),facts=readyFilesystemFactsV1(path);if(facts.freeBytes===null||typeof facts.totalBytes!=="number"||facts.totalBytes<=0||facts.freeBytes>facts.totalBytes||readyDiskGuardV1(path,facts))throw Error("Measured physical Process matrix floor required");return Object.freeze({role,freeBytes:facts.freeBytes,totalBytes:facts.totalBytes,freeInodes:facts.freeInodes,totalInodes:facts.totalInodes??null});});
}

/** 🧰️ Publishes a short-lived worker-signed observation only after real issued Chromium and compiler preflights. */
export async function publishProcessMatrixReadinessV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),machine=readFleetMachineV1(root);
 if(!machine||resolve(root)!==root||!sameCallerCheckoutV1(authority.original,root)||!(process.platform==="linux"||process.platform==="darwin"||process.platform==="win32"))throw Error("Actual fleet worker checkout required");
 const source=await captureProcessReadinessSourceV1(root,invocation,control);await requireExistingRepositoryCompilerV1(root,invocation,control);const context=systemToolContextV1(root,control,environment),browser=await verifyToolV1(toolRowV1("chromium",environment),context,control.signal),rust=await verifyToolV1(toolRowV1("rust",environment),context,control.signal);
 if(browser.status!=="ok"||!browser.location||!browser.pin||rust.status!=="ok"||!rust.pin)throw Error("Verified pinned Chromium and Rust required");
 const facts:ProcessMatrixReadinessFactsV1={version:1,worker:machine.originId,platform:process.platform,observedMs:Date.now(),browserPin:browser.pin,browserLocation:browser.location,rustPin:rust.pin,compilerPreflight:true,source,volumes:volumes(root)},text=processMatrixReadinessTextV1(facts),signed=signFleetDocumentV1(root,"worker",PROCESS_MATRIX_READINESS_LABEL_V1,text);
 if(!signed||signed.origin!==machine.originId)throw Error("Actual fleet worker signer required");checkResourceLeaseControl(control);
 const path=receiptPath(root),temporary=path+"."+randomBytes(8).toString("hex")+".tmp",receipt=JSON.stringify({version:1,facts,signature:signed.signature})+"\n";if(Buffer.byteLength(receipt)>schema.policy.maximumReceiptBytes)throw Error("Bounded readiness receipt required");await mkdir(dirname(path),{recursive:true});try{await writeFile(temporary,receipt,{flag:"wx",mode:0o600});await requireProcessReadinessSourceV1(root,source,control.signal);checkResourceLeaseControl(control);await rename(temporary,path);}finally{await rm(temporary,{force:true});}
}

/** 🛂️ Rechecks current local volume floors and a fresh fleet-signed observation for this worker. */
export async function requireProcessMatrixReadinessV1(root:string,worker:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal):Promise<number>{
 signal.throwIfAborted();const machine=readFleetMachineV1(root),store=environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(root),path=receiptPath(root),info=lstatSync(path);if(!machine||machine.originId!==worker||!store||!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>schema.policy.maximumReceiptBytes)throw Error("Actual signed Process matrix readiness required");
 const value:unknown=JSON.parse(readFileSync(path,"utf8")),registry=createFleetRegistryV1({storeRoot:store,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(root),"pins-process-matrix-ready.json")});
 const facts=await verifyProcessMatrixReadinessV1(value,worker,process.platform,Date.now(),(origin,text,signature)=>verifyFleetDocumentV1(registry,origin,"worker",PROCESS_MATRIX_READINESS_LABEL_V1,text,signature));signal.throwIfAborted();
 await requireProcessReadinessSourceV1(root,facts.source,signal);const location=lstatSync(facts.browserLocation);if(!location.isDirectory()&&!location.isFile()||location.isSymbolicLink())throw Error("Observed Chromium location unavailable");volumes(root);signal.throwIfAborted();const until=facts.observedMs+PROCESS_MATRIX_READINESS_MAX_AGE_MS_V1;if(Date.now()>=until)throw Error("Process matrix readiness expired during observation");return until;
}

/** 🌱️ Runs one bounded, failure-contained advisory observation under the marked tools stage. */
export async function publishProcessMatrixReadinessAdvisoryV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>,success:boolean,publish:typeof publishProcessMatrixReadinessV1=publishProcessMatrixReadinessV1):Promise<boolean>{
 const policy=schema.policy;if(!success||environment[policy.environment]!==policy.enabled)return false;
 const result=await withContainedIssuedResourceControlV1(control,contained=>withRequestedIssuedResourceControlV1(contained,policy.maximumMilliseconds,phase=>publish(root,invocation,phase,environment)));checkResourceLeaseControl(control);return result.status==="completed";
}

