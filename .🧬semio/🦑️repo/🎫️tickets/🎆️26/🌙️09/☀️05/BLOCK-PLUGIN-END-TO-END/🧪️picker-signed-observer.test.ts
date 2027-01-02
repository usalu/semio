import { expect,test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "./picker-signed-observer.json";
import { PickerSignedObservation, installPickerWorkerCapture } from "./🧪️picker-signed-observer.ts";
import { verifyBrowserActorPickerCustodyV1 } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts";
const root = resolve(import.meta.dir, "🗑️generated/picker-stage/tree");
const parser = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts")).href);
const {clientInstanceId,spaceId,documentId,surfaceId,activationGeneration,instanceId,appId,windowKindId,windowId,actionId,operationId,generation,baseRevision,published}=fixture;
const scope={clientInstanceId,spaceId,documentId,surfaceId,activationGeneration,instanceId,appId,windowKindId,windowId,actionId};
const loan={kind:1,maximumFileBytes:100,loan:{operationId,generation,instanceId,documentId,baseRevision}};
const origin={activationGeneration,actionSequence:4,instanceId,documentId,surfaceId,appId,windowKindId,windowId,actionId};
const base={kind:"browser-actor-action-result",scope:{spaceId,documentId},verifiedSurfaceId:surfaceId,appChannelVersion:29,activationGeneration,instanceId,surfaceRevision:1,actionSequence:9,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[[1]],historyPatches:[]};
const custody={...base,pickerCustody:[{effectIndex:0,issued:loan,origin,publishedAvailable:true}]};
const complete={...base,actionSequence:10,hostEffects:[],originalMediaReceipt:{operationId,phase:"complete",result:"accepted",published}};
const parse=(value:any)=>({...parser.parseBrowserActorActionResultV1(value),clientInstanceId});
const source={},other={};
const effect={requestFileOpen:{args:{originalMedia:loan}}};
const make=()=>new PickerSignedObservation(scope,(action:any)=>verifyBrowserActorPickerCustodyV1(action,[effect] as any));
test("observes only the exact issuing worker, signed action and picked loan",()=>{
 const obs=make();expect(obs.accept(source,parse(custody))?.kind).toBe("custody");
 expect(obs.accept(other,parse(complete))).toBeUndefined();
 expect(obs.accept(source,{...parse(complete),clientInstanceId:"different"})).toBeUndefined();
 expect(obs.accept(source,{...parse(complete),scope:{spaceId,documentId:"elsewhere"}})).toBeUndefined();
 expect(obs.accept(source,{...parse(complete),activationGeneration:"13"})).toBeUndefined();
 expect(obs.accept(source,{...parse(complete),originalMediaReceipt:{...complete.originalMediaReceipt,operationId:"ffffffffffffffff"}})).toBeUndefined();
 expect(obs.accept(source,parse(complete))).toEqual({kind:"published",value:published});
 expect(obs.accept(source,parse(complete))).toBeUndefined();
});
test("foreign action or effect cannot establish custody",()=>{
 const wrong=make();expect(wrong.accept(source,parse({...custody,pickerCustody:[{...custody.pickerCustody[0],origin:{...origin,windowId:"different"}}]}))).toBeUndefined();
 const bad=new PickerSignedObservation(scope,(action:any)=>verifyBrowserActorPickerCustodyV1(action,[{other:{}}] as any));
 expect(()=>bad.accept(source,parse(custody))).toThrow("picker-custody.effect-mismatch");
});
test("capture copies worker wire, bounds queue and reports loss",()=>{
 class FakeWorker extends EventTarget { emit(data:any){this.dispatchEvent(new MessageEvent("message",{data}));} }
 const previous=(globalThis as any).window;const target:any={Worker:FakeWorker};(globalThis as any).window=target;
 try { installPickerWorkerCapture();const worker=new target.Worker();const wire=new Uint8Array([1,2]);worker.emit({wire});wire[0]=9;expect(target.__semioPickerWire.drain()).toEqual({records:[{source:1,wire:[1,2]}],overflow:false});for(let i=0;i<17;i++)worker.emit({wire});expect(target.__semioPickerWire.drain().overflow).toBe(true); }
 finally {(globalThis as any).window=previous;}
});
