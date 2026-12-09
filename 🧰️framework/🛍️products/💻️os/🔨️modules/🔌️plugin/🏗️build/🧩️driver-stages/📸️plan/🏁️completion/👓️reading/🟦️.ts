import {createHash} from "node:crypto";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {artifactsStorageSchema,withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "@semio-tech/repo-lib/artifacts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,type PreparedComponentCutV1} from "../../✅️held/🟦️.ts";
import {componentModelRequestV1} from "../../../../../📦️model/📋️contract/🟦️.ts";
import {readRetainedComponentModelV1} from "../../../../../📦️model/👓️reading/🟦️.ts";
import {verifyInspectedBrowserReceiptV1} from "../../../../../🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import {readArtifactBytesV1} from "../../../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {componentStageTargetV1} from "../../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import {componentModuleOwnerV1} from "../../../../../📇️registry/📦️deployment/🟦️.ts";
import {builtPluginModulesRootIn} from "../../../../../../🧑‍💻dev/♻️activation/🟦️.ts";
import {sourceCutProductsRootV1} from "../../../../../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

type Row=Readonly<{pluginId:string;cratePath:string;directoryName:string}>;
type Completion=Readonly<{version:1;plugin:string;cratePath:string;package:string;profile:"prototype";sourceCutDigest:string;modelGeneration:string;emitterPin:unknown;browserReceiptSha256:string}>;
const limit=16*1024*1024,sha=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
const samePin=(left:unknown,right:unknown):boolean=>{if(left===null||right===null)return left===right;if(!left||!right||typeof left!=="object"||typeof right!=="object")return false;return ["version","mode","platform","binarySha256","receiptSha256","indexSha256"].every(key=>(left as Record<string,unknown>)[key]===(right as Record<string,unknown>)[key]);};
type Group=Parameters<Parameters<typeof withRepositoryArtifactGroupTaskV1>[2]>[0];
type Store=Parameters<Parameters<typeof withRepositoryCacheStoreV1>[4]>[0];
declare const completionGroupBrand:unique symbol;
export type PreparedBrowserCompletionGroupV1=Readonly<{readonly [completionGroupBrand]:true}>;
type Scope=Readonly<{invocation:ScriptInvocation;group:Group;store:Store;members:ReadonlyMap<string,string>;recheck:()=>Promise<void>}>;
type Item=Readonly<{row:Row;target:ReturnType<typeof componentStageTargetV1>;browser:string;bytePath:string;completionPath:string;initial:Awaited<ReturnType<typeof readArtifactBytesV1>>;completion:Completion;intent:Parameters<typeof readRetainedComponentModelV1>[0];model:ReturnType<typeof componentModelRequestV1>}>;
const scopes=new WeakMap<object,Scope>();

/** 🔐️ Borrows one verified member only inside its original live completion group. */
export async function withPreparedBrowserCompletionMemberV1<T>(value:PreparedBrowserCompletionGroupV1,invocation:ScriptInvocation,pluginId:string,body:(artifact:Group["artifacts"][number],store:Store)=>Promise<T>):Promise<T>{
 const scope=scopes.get(value);if(!scope||scope.invocation!==invocation||typeof body!=="function")throw Error("Live prepared completion group required");const path=scope.members.get(pluginId),artifact=scope.group.artifacts.find(row=>row.path===path);if(!artifact)throw Error("Prepared completion member required");await scope.recheck();const result=await body(artifact,scope.store);await scope.recheck();return result;
}


/** 🧮️ Requires one cut-qualified completion for every distinct selected plugin. */
export function requireCompletionRosterV1(selected:readonly string[],records:readonly Readonly<{plugin:string;sourceCutDigest:string;profile:string}>[],digest:string,profile:string):void{
 if(!selected.length||new Set(selected).size!==selected.length||records.length!==selected.length||new Set(records.map(row=>row.plugin)).size!==records.length||records.some(row=>!selected.includes(row.plugin)||row.sourceCutDigest!==digest||row.profile!==profile))throw Error("Exact prepared completion roster required");
}

/** 🔐️ Retains every producer completion, model, browser receipt and browser module for one consumer. */
export async function withPreparedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 const cut=requirePreparedComponentCutV1(proof,invocation,control),selected=rows.map(row=>row.pluginId),modules=builtPluginModulesRootIn(workspace,"prototype",{version:1,sourceDigest:cut.sourceDigest});
 if(!rows.length||new Set(selected).size!==rows.length||new Set(rows.map(row=>row.directoryName)).size!==rows.length||typeof body!=="function")throw Error("Distinct prepared component declarations required");
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,async(store,phase)=>{
  const products=sourceCutProductsRootV1(store.root,{version:1,sourceDigest:cut.sourceDigest}),policy=artifactsStorageSchema.definitions.Protocol.const,items:Item[]=[];
  for(const row of rows){
   const plan=requirePreparedComponentCutPlanV1(proof,invocation,phase,new Set([row.pluginId])),target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,row.cratePath,"Cargo.toml"));
   if(target.pluginId!==row.pluginId||target.cratePath!==row.cratePath||plan.passes.length!==1||plan.passes[0]?.packages.length!==1||plan.passes[0].packages[0]?.name!==target.packageName||(plan.jobs?.length??0)!==0||Object.values(plan.stageAfter??{}).some(value=>value.length))throw Error("Exact prepared completion target required");
   const browser=join(modules,row.directoryName),bytePath=join(modules,".r",row.directoryName),completionPath=join(modules,".c",row.directoryName),initial=await readArtifactBytesV1(join(completionPath,"completion.json"),limit,phase.signal),value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(initial));
   if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed prepared browser completion required");const completion=value as Completion;
   if(completion.plugin!==row.pluginId||completion.cratePath!==row.cratePath||completion.package!==target.packageName)throw Error("Prepared completion target differs");
   const intent={version:1 as const,mode:"prototype" as const,pluginId:row.pluginId,cratePath:row.cratePath},model=componentModelRequestV1(products,intent,completion.modelGeneration);
   items.push({row,target,browser,bytePath,completionPath,initial,completion,intent,model});
  }
  requireCompletionRosterV1(selected,items.map(item=>item.completion),cut.sourceDigest,"prototype");
  const requests=items.flatMap(item=>[item.model,{version:1 as const,path:item.browser,owner:componentModuleOwnerV1(item.row.cratePath),maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles},{version:1 as const,path:item.bytePath,owner:"browser-receipt:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1},{version:1 as const,path:item.completionPath,owner:"browser-completion:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1}]);
  return withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,requests,retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
   for(const item of items){
    const artifact=(path:string)=>{const found=held.artifacts.find(row=>row.path===path);if(!found)throw Error("Complete prepared artifact group required");return found;},modelArtifact=artifact(item.model.path),browser=artifact(item.browser),byteReceipt=artifact(item.bytePath),completion=artifact(item.completionPath);
    if(JSON.stringify(completion.files)!==JSON.stringify(["completion.json"])||JSON.stringify(byteReceipt.files)!==JSON.stringify(["receipt.json"]))throw Error("Exact prepared receipt artifacts required");
    if(sha(await readArtifactBytesV1(join(completion.path,"completion.json"),limit,held.control.signal))!==sha(item.initial))throw Error("Prepared completion changed");
    const model=await readRetainedComponentModelV1(item.intent,modelArtifact),bytes=await readArtifactBytesV1(join(byteReceipt.path,"receipt.json"),limit,held.control.signal),receipt:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
    if(sha(bytes)!==item.completion.browserReceiptSha256||model.receipt.packageId!==item.target.packageId||!samePin(model.descriptorEmitter?.emitter??null,item.completion.emitterPin))throw Error("Prepared model and completion differ");
    const identity={owner:componentModuleOwnerV1(item.row.cratePath),plugin:item.row.pluginId,package:item.target.packageName,profile:"prototype" as const,sourceTreeDigest:model.receipt.sourceTreeDigest,provenanceSha256:model.receipt.provenanceSha256,sourceCutDigest:cut.sourceDigest};
    if(!verifyInspectedBrowserReceiptV1(browser.files,browser.fileDigests,browser.fileBytes,receipt,identity,held.control.signal))throw Error("Prepared browser receipt differs");
   }
   const recheck=async()=>{requirePreparedComponentCutV1(proof,invocation,held.control);await held.recheck();requirePreparedComponentCutV1(proof,invocation,held.control);};await recheck();const token=Object.freeze({}) as PreparedBrowserCompletionGroupV1;scopes.set(token,{invocation,group:held,store,members:new Map(items.map(item=>[item.row.pluginId,item.browser])),recheck});try{const result=await body(token,recheck);await recheck();return result;}finally{scopes.delete(token);}
  }));
 });
}
