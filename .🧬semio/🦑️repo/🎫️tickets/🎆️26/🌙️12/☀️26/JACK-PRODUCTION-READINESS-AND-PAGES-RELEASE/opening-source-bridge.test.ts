import {expect,test} from "bun:test";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {createContext,Script} from "node:vm";
import {KernelOriginalBootstrapStock,originalBootstrapStockFromWire} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import {pluginComponentBridgeSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import {hostShimSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import {guestFactorySource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/✂️worker-vm-source/🟦️.ts";
import {APP_CHANNEL_VERSION} from "@semio-tech/framework-os";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🧪️tests/🧫️fixtures/🔣️.json";

test("worker-owned source reaches the actual generated bridge and settles paid close",async()=>{
 const dir=await mkdtemp(join(import.meta.dirname,"🗑️generated","bridge-handoff-")),stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture)),original=stock.admit(),events:any[]=[];let dispatch!:(event:{data:any})=>Promise<void>,receipts=0,returns=0;
 try{
  await writeFile(join(dir,"bridge.mjs"),pluginComponentBridgeSource("guest"));await writeFile(join(dir,"🟨️.js"),hostShimSource());
  await writeFile(join(dir,"guest.js"),guestFactorySource(`let staged;const receipt=()=>({input:staged.input,spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},workUnitsSpent:0n});export const reactor={channelVersion:async()=>${APP_CHANNEL_VERSION},stageActorContextBudget:b=>{staged=b},admitActorContext:async()=>({...receipt(),ready:true}),admitActorInput:async()=>({...receipt(),ready:true,disposition:"admitted"}),closeActorContext:async()=>({...receipt(),complete:true,blocked:false})};`));
  const bridge=await import(pathToFileURL(join(dir,"bridge.mjs")).href),vm=createContext({URL,AbortController,TextDecoder,TextEncoder,performance:{now:()=>1,timeOrigin:0},console,setInterval:()=>null,clearInterval(){},WebAssembly:{Suspending:class{},promising:(f:unknown)=>f},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(event:any)=>{events.push(event);if(event.kind==="original-turn-receipt"){stock.receive(original,event.receipt);receipts++}if(event.kind==="original-source-close"&&event.sourceClosed){stock.returnClosed(original,true);returns++}},addEventListener:(kind:string,listener:typeof dispatch)=>{if(kind==="message")dispatch=listener}},fakeImport:async()=>bridge});
  const source=shardWorkerSource(),anchor="await import(/* @vite-ignore */ moduleUrl)";expect(source.split(anchor)).toHaveLength(2);new Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(vm);new Script("armGuestRuntimeDiagnostics=async()=>{};coreModules.release=()=>[];").runInContext(vm);
  await dispatch({data:{kind:"activate",requestId:"exact",actorId:"alpha",activationGeneration:1n,moduleUrl:"https://site.invalid/bridge",originalAdmission:original}});expect(events.find(row=>row.kind==="result"&&row.requestId==="exact")?.ok).toBe(true);expect(stock.liveSources).toBe(1);
  await dispatch({data:{kind:"dispose",actorId:"alpha",activationGeneration:1n}});expect(events.filter(row=>row.kind==="original-source-close").map(row=>row.sourceClosed)).toEqual([true]);expect(receipts).toBe(2);expect(returns).toBe(1);expect(stock.liveSources).toBe(0);
 }finally{await rm(dir,{recursive:true,force:true})}
});
