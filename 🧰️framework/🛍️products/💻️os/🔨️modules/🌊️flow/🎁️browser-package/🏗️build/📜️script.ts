#!/usr/bin/env repo
import type {ArtifactPublicationOptions} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {resolve} from "node:path";
import {isMainModuleV1} from "../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
import {BundleScript,ScriptRouter,receiveScriptProcessInvocation,runScriptMain} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {buildAdmittedWasmWebV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🕸️wasm-build/🟦️.ts";
import {bundleFlowBrowserModule,publishFlowBrowserPackage} from "../../../../📦️packages/🟦️typescript/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts";
const family=resolve(import.meta.dirname,"../../📦️packages/🦀️rust");
/** 🏗️ Produces the browser package from authored Rust and publication sources under its received Original. */
export class WasmScript extends BundleScript {
 async run(segments:string[],onPublished?:ArtifactPublicationOptions["onPublished"]):Promise<void>{
  if(segments.length)throw Error("Wasm producer accepts no arguments");
  const graph=(this.invocation.capabilities as {flowTask?:unknown}).flowTask!==undefined;
  if(graph&&onPublished)throw Error("Native Flow publication observer requires an ordinary producer");
  const control=scriptCompilerAdmissionControlV1(this.invocation,"wasm:build",0);
  const run=async(actual:typeof control,taskSource?:unknown)=>{
   const bundled=await bundleFlowBrowserModule(this.invocation,actual);
   await buildAdmittedWasmWebV1({
    producer:"browser-module",invocation:this.invocation,control:actual,rsDir:family,componentDir:resolve(family,"../../🧩️component/📦️packages/🦀️rust"),
    logPrefix:"os/flow/browser-package",wasmBaseName:"flow_core",
    pkg:{name:"@semio-tech/flow-core",files:["flow_core_bg.wasm","flow_core.js","flow_core.d.ts","flow_core_bg.wasm.d.ts"],main:"flow_core.js",module:"flow_core.js",types:"flow_core.d.ts"},
    consume:capture=>publishFlowBrowserPackage(capture,this.invocation,{bundled,taskSource,onPublished}),
   });
  };
  if(graph){
   const {withBuildFlowTaskSourceV1}=await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/🟦️.ts");
   await withBuildFlowTaskSourceV1(this.invocation,control,(token,actual)=>run(actual,token));
  }else await run(control);
 }
}
const router=new ScriptRouter(import.meta.dirname).register("wasm",WasmScript);
if(isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original,defaultCommand:"wasm"}));
