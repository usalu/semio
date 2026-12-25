import {createHash} from "node:crypto";
import {lstat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {artifactsStorageSchema,withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "@semio-tech/repo-lib/artifacts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,requirePreparedComponentFactoryRostersV1,requirePreparedVariantPluginsV1,type PreparedComponentCutV1} from "../../✅️held/🟦️.ts";
import {requireRetainedBrowserSourceV1,requireRetainedBrowserSourcePlanV1,requireRetainedBrowserFactoryRostersV1,type RetainedBrowserSourceV1} from "../../🔏️retained-browser/🟦️.ts";
import {componentModelRequestV1} from "../../../../../📦️model/📋️contract/🟦️.ts";
import {readRetainedComponentModelV1} from "../../../../../📦️model/👓️reading/🟦️.ts";
import {verifyInspectedBrowserReceiptV1} from "../../../../../🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import {readArtifactBytesV1} from "../../../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {componentStageTargetV1} from "../../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import {compiledComponentFromDescriptorV1} from "../../../../../📇️registry/🔎️discovery/🟦️.ts";
import {decodeRegistryDescriptorV1} from "../../../../../📇️registry/🧬️schema/🟦️.ts";
import {parseDeployedRegistryEntryV1,type DeployedRegistryEntryV1} from "../../../../../📇️registry/🔎️discovery/🧬️schema/🟦️.ts";
import type {DescriptorEmitterPinV1} from "../../../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {componentModuleOwnerV1,MODULE_BRIDGE_FILE} from "../../../../../📇️registry/📦️deployment/🟦️.ts";
import {builtPluginModulesRootIn} from "../../../../../../🧑‍💻dev/♻️activation/🟦️.ts";
import {sourceCutProductsRootV1} from "../../../../../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import groupSchema from "../🧩️members/🧬️schema/🔣️.json" with {type:"json"};
import {requireBrowserComponentGroupV1,browserComponentProvenanceV1,type BrowserComponentGroupV1} from "../🧩️members/🟦️.ts";
import type {ComponentFactoryRosterV1} from "../../🟦️.ts";
import {combineComponentDescriptorPairsV1} from "../../../../../🖨️describe/🧩️merge/🧩️core/🟦️.ts";
import {encodeComponentReceiptV1} from "../../../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import {parseComponentSourcesV1} from "../../../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {hostGuestContractIdentityV1,readHostGuestContractIdentityV1} from "../../../../../🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import {admitTranspileReceiptV1,verifyPublishedCoresV1} from "../../../../../🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import {browserFactoryReceiptFileV1,pluginComponentBridgeSource} from "../../../../../🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";

type Row=Readonly<{pluginId:string;cratePath:string;directoryName:string}>;
type Completion=Readonly<{version:1;plugin:string;cratePath:string;package:string;profile:"prototype"|"release";sourceCutDigest:string;modelGeneration:string;emitterPin:unknown;browserReceiptSha256:string}>;
const limit=16*1024*1024,sha=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
const samePin=(left:unknown,right:unknown):boolean=>{if(left===null||right===null)return left===right;if(!left||!right||typeof left!=="object"||typeof right!=="object")return false;return ["version","mode","platform","binarySha256","receiptSha256","indexSha256"].every(key=>(left as Record<string,unknown>)[key]===(right as Record<string,unknown>)[key]);};
/** 🔏️ Requires the stored completion to name the emitter just verified for this request. */
export function requirePreparedCompletionEmitterV1(expected:DescriptorEmitterPinV1,actual:unknown):void {
 if(!samePin(expected,actual))throw Error("Prepared browser completion emitter differs");
}

type Group=Parameters<Parameters<typeof withRepositoryArtifactGroupTaskV1>[2]>[0];
type Store=Parameters<Parameters<typeof withRepositoryCacheStoreV1>[4]>[0];
declare const completionGroupBrand:unique symbol;
export type PreparedBrowserCompletionGroupV1=Readonly<{readonly [completionGroupBrand]:true}>;
type Scope=Readonly<{invocation:ScriptInvocation;group:Group;store:Store;members:ReadonlyMap<string,string>;projections:readonly DeployedRegistryEntryV1[];recheck:()=>Promise<void>}>;
type Item=Readonly<{row:Row;target:ReturnType<typeof componentStageTargetV1>;browser:string;bytePath:string;completionPath:string;initial:Awaited<ReturnType<typeof readArtifactBytesV1>>;completion:Completion;intent:Parameters<typeof readRetainedComponentModelV1>[0];model:ReturnType<typeof componentModelRequestV1>}>;
type FactoryItem=Readonly<{row:Row;target:ReturnType<typeof componentStageTargetV1>;roster:ComponentFactoryRosterV1;browser:string;bytePath:string;completionPath:string;initial:Uint8Array;completion:BrowserComponentGroupV1;models:readonly Readonly<{intent:Parameters<typeof readRetainedComponentModelV1>[0];request:ReturnType<typeof componentModelRequestV1>}>[]}>;
const scopes=new WeakMap<object,Scope>();

/** 🔐️ Borrows one verified member only inside its original live completion group. */
export async function withPreparedBrowserCompletionMemberV1<T>(value:PreparedBrowserCompletionGroupV1,invocation:ScriptInvocation,pluginId:string,body:(artifact:Group["artifacts"][number],store:Store)=>Promise<T>):Promise<T>{
 const scope=scopes.get(value);if(!scope||scope.invocation!==invocation||typeof body!=="function")throw Error("Live prepared completion group required");const path=scope.members.get(pluginId),artifact=scope.group.artifacts.find(row=>row.path===path);if(!artifact)throw Error("Prepared completion member required");await scope.recheck();const result=await body(artifact,scope.store);await scope.recheck();return result;
}

/** 📕️ Borrows the catalog row proved by the selected prototype's browser and model evidence. */
export async function withPreparedVariantProjectionV1<T>(value:PreparedBrowserCompletionGroupV1,invocation:ScriptInvocation,body:(entries:readonly DeployedRegistryEntryV1[])=>Promise<T>):Promise<T>{
 const scope=scopes.get(value);
 if(!scope||scope.invocation!==invocation||!scope.projections.length)throw Error("Live prepared variant projection required");
 await scope.recheck();
 const result=await body(scope.projections);
 await scope.recheck();
 return result;
}


/** 🧮️ Requires one cut-qualified completion for every distinct selected plugin. */
export function requireCompletionRosterV1(selected:readonly string[],records:readonly Readonly<{plugin:string;sourceCutDigest:string;profile:string}>[],digest:string,profile:string):void{
 if(!selected.length||new Set(selected).size!==selected.length||records.length!==selected.length||new Set(records.map(row=>row.plugin)).size!==records.length||records.some(row=>!selected.includes(row.plugin)||row.sourceCutDigest!==digest||row.profile!==profile))throw Error("Exact prepared completion roster required");
}

/** 🏭️ Admits a group receipt only for the exact prepared factory declarations. */
export function requirePreparedFactoryCompletionV1(value:unknown,roster:ComponentFactoryRosterV1,digest:string):BrowserComponentGroupV1{
 if(validateJsonSchemaSubset(groupSchema,value).length)throw Error("Closed browser component group required");
 const group=value as BrowserComponentGroupV1,declarations=roster.shards.map(row=>({component:row.component,package:row.package,cratePath:row.manifest.slice(0,-"/Cargo.toml".length)}));
 return requireBrowserComponentGroupV1(group,{sourceCutDigest:digest,plugin:roster.plugin,profile:"prototype",descriptorSha256:group.descriptorSha256,browserReceiptSha256:group.browserReceiptSha256},declarations);
}

type CompletionSourceV1=Readonly<{kind:"prepared";proof:PreparedComponentCutV1;expectedEmitter?:DescriptorEmitterPinV1}|{kind:"retained";proof:RetainedBrowserSourceV1}>;
/** 🔐️ Retains every producer completion, model, browser receipt and browser module for one prepared consumer. */
export function withPreparedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>,mode:"prototype"|"release"="prototype"):Promise<T>{
 return withBrowserCompletionsV1(workspace,invocation,control,{kind:"prepared",proof},rows,body,mode);
}
/** ♻️ Reuses a present singleton completion under the same prepared artifact leases as a fresh build. */
export async function withReusablePreparedBrowserCompletionV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,row:Row,expectedEmitter:DescriptorEmitterPinV1,body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<void>):Promise<boolean>{
 const cut=requirePreparedComponentCutV1(proof,invocation,control);
 if(!row.directoryName||row.directoryName==="."||row.directoryName===".."||row.directoryName.includes("/")||row.directoryName.includes("\\"))throw Error("Exact prepared completion directory required");
 const modules=builtPluginModulesRootIn(workspace,"prototype",{version:1,sourceDigest:cut.sourceDigest});
 try{await lstat(join(modules,".c",row.directoryName,"completion.json"));}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}
 await withBrowserCompletionsV1(workspace,invocation,control,{kind:"prepared",proof,expectedEmitter},[row],body);
 return true;
}

/** 🔐️ Retains the same verified singleton completion group under a held read-only browser source. */
export function withRetainedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:RetainedBrowserSourceV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 return withBrowserCompletionsV1(workspace,invocation,control,{kind:"retained",proof},rows,body);
}
async function withBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,source:CompletionSourceV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>,mode:"prototype"|"release"="prototype"):Promise<T>{
 const requireCut=(phase:ResourceLeaseControl)=>source.kind==="prepared"?requirePreparedComponentCutV1(source.proof,invocation,phase):requireRetainedBrowserSourceV1(source.proof,invocation,phase);
 const cut=requireCut(control),selected=rows.map(row=>row.pluginId),modules=builtPluginModulesRootIn(workspace,mode,{version:1,sourceDigest:cut.sourceDigest});
 if(!rows.length||new Set(selected).size!==rows.length||new Set(rows.map(row=>row.directoryName)).size!==rows.length||typeof body!=="function")throw Error("Distinct prepared component declarations required");
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,async(store,phase)=>{
  const products=sourceCutProductsRootV1(store.root,{version:1,sourceDigest:cut.sourceDigest}),policy=artifactsStorageSchema.definitions.Protocol.const,items:Item[]=[],factories:FactoryItem[]=[],rosters=source.kind==="prepared"?await requirePreparedComponentFactoryRostersV1(source.proof,invocation,phase,new Set(selected)):await requireRetainedBrowserFactoryRostersV1(source.proof,invocation,phase,new Set(selected));
  const replaced=source.kind==="prepared"?requirePreparedVariantPluginsV1(source.proof,invocation,phase):[];
  for(const entry of rows){
   const variant=replaced.find(plugin=>plugin.pluginId===entry.pluginId);
   const manifest=variant?.manifest??join(entry.cratePath,"Cargo.toml");
   const target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,manifest),variant);
   const row=variant?{...entry,cratePath:target.cratePath}:entry;
   const plan=source.kind==="prepared"?requirePreparedComponentCutPlanV1(source.proof,invocation,phase,new Set([row.pluginId])):requireRetainedBrowserSourcePlanV1(source.proof,invocation,phase,new Set([row.pluginId]));
   const roster=rosters.find(value=>value.plugin===row.pluginId),browser=join(modules,row.directoryName),bytePath=join(modules,".r",row.directoryName),completionPath=join(modules,".c",row.directoryName);
   if(target.pluginId!==row.pluginId||target.cratePath!==row.cratePath||variant&&target.directoryName!==row.directoryName||plan.passes.length!==1||(plan.jobs?.length??0)!==0||Object.values(plan.stageAfter??{}).some(value=>value.length))throw Error("Exact prepared completion target required");
   if(roster){
    if(source.kind==="prepared"&&source.expectedEmitter)throw Error("Expected emitter requires a singleton completion");
    if(roster.owner.name!==target.packageName||roster.owner.manifest!==row.cratePath+"/Cargo.toml"||target.directoryName!==row.directoryName||plan.passes[0]?.packages.length!==roster.shards.length||roster.shards.some(shard=>!plan.passes[0]!.packages.some(member=>member.name===shard.package&&resolve(member.manifest)===resolve(workspace,shard.manifest))))throw Error("Exact prepared factory plan required");
    const initial=await readArtifactBytesV1(join(completionPath,"completion.json"),limit,phase.signal),value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(initial)),completion=requirePreparedFactoryCompletionV1(value,roster,cut.sourceDigest),models=completion.members.map(member=>{const intent={version:1 as const,mode:"prototype" as const,pluginId:row.pluginId,cratePath:member.cratePath};return {intent,request:componentModelRequestV1(products,intent,member.modelGeneration)};});
    factories.push({row,target,roster,browser,bytePath,completionPath,initial,completion,models});continue;
   }
   if(plan.passes[0]?.packages.length!==1||plan.passes[0].packages[0]?.name!==target.packageName)throw Error("Exact prepared completion target required");
   const initial=await readArtifactBytesV1(join(completionPath,"completion.json"),limit,phase.signal),value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(initial));
   if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed prepared browser completion required");const completion=value as Completion;
   if(completion.plugin!==row.pluginId||completion.cratePath!==row.cratePath||completion.package!==target.packageName)throw Error("Prepared completion target differs");
   if(source.kind==="prepared"&&source.expectedEmitter)requirePreparedCompletionEmitterV1(source.expectedEmitter,completion.emitterPin);
   const intent={version:1 as const,mode,pluginId:row.pluginId,cratePath:row.cratePath},model=componentModelRequestV1(products,intent,completion.modelGeneration);
   items.push({row,target,browser,bytePath,completionPath,initial,completion,intent,model});
  }
  requireCompletionRosterV1(selected,[...items.map(item=>item.completion),...factories.map(item=>item.completion)],cut.sourceDigest,mode);
  const requests=items.flatMap(item=>[item.model,{version:1 as const,path:item.browser,owner:componentModuleOwnerV1(item.row.cratePath),maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles},{version:1 as const,path:item.bytePath,owner:"browser-receipt:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1},{version:1 as const,path:item.completionPath,owner:"browser-completion:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1}]);
  for(const item of factories)requests.push(...item.models.map(model=>model.request),{version:1,path:item.browser,owner:componentModuleOwnerV1(item.row.cratePath),maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles},{version:1,path:item.bytePath,owner:"browser-receipt:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1},{version:1,path:item.completionPath,owner:"browser-completion:"+item.row.cratePath,maximumBytes:limit,maximumFiles:1});
  return withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,requests,retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
   const projections:DeployedRegistryEntryV1[]=[];
   for(const item of items){
    const artifact=(path:string)=>{const found=held.artifacts.find(row=>row.path===path);if(!found)throw Error("Complete prepared artifact group required");return found;},modelArtifact=artifact(item.model.path),browser=artifact(item.browser),byteReceipt=artifact(item.bytePath),completion=artifact(item.completionPath);
    if(JSON.stringify(completion.files)!==JSON.stringify(["completion.json"])||JSON.stringify(byteReceipt.files)!==JSON.stringify(["receipt.json"]))throw Error("Exact prepared receipt artifacts required");
    if(sha(await readArtifactBytesV1(join(completion.path,"completion.json"),limit,held.control.signal))!==sha(item.initial))throw Error("Prepared completion changed");
    const model=await readRetainedComponentModelV1(item.intent,modelArtifact),bytes=await readArtifactBytesV1(join(byteReceipt.path,"receipt.json"),limit,held.control.signal),receipt:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
    if(sha(bytes)!==item.completion.browserReceiptSha256||model.receipt.packageId!==item.target.packageId||!samePin(model.descriptorEmitter?.emitter??null,item.completion.emitterPin))throw Error("Prepared model and completion differ");
    if(source.kind==="prepared"&&source.expectedEmitter){
     const [guest,host]=await Promise.all([readHostGuestContractIdentityV1(model.root),hostGuestContractIdentityV1(cut.sourceRoot,held.control.signal)]);
     if(!guest||guest.schema!==host.schema||guest.digest!==host.digest)throw Error("Prepared browser host and guest contracts differ");
    }
    const identity={owner:componentModuleOwnerV1(item.row.cratePath),plugin:item.row.pluginId,package:item.target.packageName,profile:mode,sourceTreeDigest:model.receipt.sourceTreeDigest,provenanceSha256:model.receipt.provenanceSha256,sourceCutDigest:cut.sourceDigest};
    if(!verifyInspectedBrowserReceiptV1(browser.files,browser.fileDigests,browser.fileBytes,receipt,identity,held.control.signal))throw Error("Prepared browser receipt differs");
    const own=replaced.find(plugin=>plugin.pluginId===item.row.pluginId);
    if(own){
     const descriptor=decodeRegistryDescriptorV1(await readArtifactBytesV1(model.descriptor,limit,held.control.signal),model.descriptor);
     const manifest=descriptor.manifest as {apps?:readonly {id:string}[]}|undefined;
     const expected=new Set(own.apps.flatMap(id=>[id,id.replace(/#editor$/u,"#viewer")]));
     if(own.apps.length&&(!manifest?.apps||manifest.apps.length!==expected.size||new Set(manifest.apps.map(app=>app.id)).size!==expected.size||manifest.apps.some(app=>!expected.has(app.id))))throw Error("Prepared variant application roster differs");
     const {manifestPath,crateRoot:_crateRoot,ownerRoot:_ownerRoot,...source}=item.target;
     projections.push(Object.freeze(parseDeployedRegistryEntryV1(compiledComponentFromDescriptorV1(source,descriptor,[],manifestPath))));
    }
   }
   for(const item of factories){
    const artifact=(path:string)=>{const found=held.artifacts.find(row=>row.path===path);if(!found)throw Error("Complete prepared artifact group required");return found;},browser=artifact(item.browser),byteReceipt=artifact(item.bytePath),completion=artifact(item.completionPath),read=(name:string)=>readArtifactBytesV1(join(browser.path,name),limit,held.control.signal);
    if(JSON.stringify(completion.files)!==JSON.stringify(["completion.json"])||JSON.stringify(byteReceipt.files)!==JSON.stringify(["receipt.json"])||sha(await readArtifactBytesV1(join(completion.path,"completion.json"),limit,held.control.signal))!==sha(item.initial))throw Error("Exact unchanged factory completion required");
    const pairs:{jsonBytes:Uint8Array;packBytes:Uint8Array}[]=[],sourceDigests:string[]=[];
    for(const [index,member] of item.completion.members.entries()){
     const modelRow=item.models[index]!,model=await readRetainedComponentModelV1(modelRow.intent,artifact(modelRow.request.path)),base=member.package.replaceAll("-","_"),raw=await read(browserFactoryReceiptFileV1(base)),sources=await read(base+".sources.json"),transpileBytes=await read(base+".transpile.json"),transpile=admitTranspileReceiptV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(transpileBytes)));
     if(model.receipt.packageId!==item.target.packageId||sha(raw)!==member.componentReceiptSha256||sha(raw)!==sha(encodeComponentReceiptV1(model.receipt))||sha(transpileBytes)!==member.transpileReceiptSha256||parseComponentSourcesV1(new TextDecoder("utf-8",{fatal:true}).decode(sources)).sourceTreeDigest!==model.receipt.sourceTreeDigest||transpile.componentReceiptSha256!==sha(raw)||transpile.rawComponentSha256!==model.receipt.wasmSha256||transpile.profile!=="prototype"||transpile.transpile.key.tools.base!==base||!browser.files.includes(base+".js"))throw Error("Prepared factory model and browser evidence differ");
     verifyPublishedCoresV1(transpile,browser.files.filter(name=>name.startsWith(base+".core")&&name.endsWith(".wasm")).map(path=>({path,bytes:browser.fileBytes![path]!,sha256:browser.fileDigests![path]!})));
     pairs.push({jsonBytes:await readArtifactBytesV1(model.descriptor,limit,held.control.signal),packBytes:await readArtifactBytesV1(model.descriptorPack,limit,held.control.signal)});sourceDigests.push(model.receipt.sourceTreeDigest);
    }
    const pair=combineComponentDescriptorPairsV1({version:1,pluginId:item.row.pluginId,packageId:item.target.packageId,mode:"prototype",shards:item.roster.shards},pairs),json=await read("🔣️.json"),pack=await read("🛂️.descriptor.semio"),bytes=await readArtifactBytesV1(join(byteReceipt.path,"receipt.json"),limit,held.control.signal);
    if(sha(json)!==sha(pair.jsonBytes)||sha(pack)!==sha(pair.packBytes)||sha(pack)!==item.completion.descriptorSha256||sha(bytes)!==item.completion.browserReceiptSha256)throw Error("Prepared factory descriptor or receipt differs");
    const names=Object.fromEntries(item.completion.members.map(member=>[member.component,member.package.replaceAll("-","_")])),bridge=pluginComponentBridgeSource(names[item.completion.members[0]!.component]!,names,"per-factory");
    if(new TextDecoder("utf-8",{fatal:true}).decode(await read(MODULE_BRIDGE_FILE))!==bridge)throw Error("Prepared factory bridge differs");
    const identity={owner:componentModuleOwnerV1(item.row.cratePath),plugin:item.row.pluginId,package:item.target.packageName,profile:"prototype" as const,sourceTreeDigest:createHash("sha256").update(JSON.stringify(sourceDigests)).digest("hex"),provenanceSha256:browserComponentProvenanceV1(item.completion),sourceCutDigest:cut.sourceDigest},receipt:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
    if(!verifyInspectedBrowserReceiptV1(browser.files,browser.fileDigests,browser.fileBytes,receipt,identity,held.control.signal))throw Error("Prepared factory browser receipt differs");
   }
   const recheck=async()=>{requireCut(held.control);await held.recheck();if(factories.length){const ids=new Set(factories.map(item=>item.row.pluginId)),current=source.kind==="prepared"?await requirePreparedComponentFactoryRostersV1(source.proof,invocation,held.control,ids):await requireRetainedBrowserFactoryRostersV1(source.proof,invocation,held.control,ids);if(JSON.stringify(current)!==JSON.stringify(factories.map(item=>item.roster)))throw Error("Held factory roster changed");}requireCut(held.control);};await recheck();const token=Object.freeze({}) as PreparedBrowserCompletionGroupV1;scopes.set(token,{invocation,group:held,store,members:new Map([...items,...factories].map(item=>[item.row.pluginId,item.browser])),projections,recheck});try{const result=await body(token,recheck);await recheck();return result;}finally{scopes.delete(token);}
  }));
 });
}
