import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import {repoToolCacheEnv} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const root=resolve(dirname(fileURLToPath(import.meta.url)),"../../../../../../..");process.env.PLAYWRIGHT_BROWSERS_PATH=repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
const path=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📦️assets-and-host-io/🟦️.ts");
const tree=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="streamAssetResponse");assert.ok(node);
const code=ts.transpileModule(node.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const {chromium}=await import("playwright"),browser=await chromium.launch({channel:"chromium",headless:true});
try {const page=await browser.newPage();const result=await page.evaluate(async code=>{
 let current=true,releaseCancel,signalCancel;const cancelled=new Promise(r=>signalCancel=r),cancelGate=new Promise(r=>releaseCancel=r),events=[];
 const stream=new ReadableStream({type:"bytes",pull(controller){events.push("pull");controller.byobRequest.view.set([5,6]);controller.byobRequest.respond(2)},cancel(){events.push("cancel-start");signalCancel();return cancelGate.then(()=>events.push("cancel-finished"))}});
 const response={ok:true,status:200,headers:new Headers({"content-length":"2"}),body:stream};
 const ports={fetch:async()=>response,ownedStep:(_n,f)=>f(),monitoredSuspension:async(name,f)=>{const v=await f();if(name==="asset-stream-read")current=false;return v},browserAssetNetworkStep:f=>f(),ASSET_RESPONSE_BYTE_CAPACITY:8,ASSET_RESPONSE_PAGE_BYTES:4,ASSET_SEAL_ATTEMPTS:1,runtime:{reserveAssetResponse:()=>true,pushAssetResponsePage:()=>events.push("page-admitted")},macrotask:async()=>{},BrowserAssetTransportFailure:Error};
 const read=new Function(...Object.keys(ports),code+"\nreturn streamAssetResponse;")(...Object.values(ports));let done=false;const task=read("https://example.invalid",false,new AbortController().signal,()=>{if(!current)throw new DOMException("retired","AbortError")}).then(()=>({name:"resolved"}),e=>({name:e.name})).finally(()=>done=true);
 await cancelled;await Promise.resolve();const during={locked:stream.locked,done};releaseCancel();const outcome=await task;return {during,afterLocked:stream.locked,outcome,events};
 },code);assert.deepEqual(result,{during:{locked:true,done:false},afterLocked:false,outcome:{name:"AbortError"},events:["pull","cancel-start","cancel-finished"]});console.log(JSON.stringify(result));}finally{await browser.close()}
