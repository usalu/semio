#!/usr/bin/env repo
import { repositoryCargoNetworkV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {checkoutSnapshotPathV1,requireCheckoutSnapshotRootV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildComponentClosureV1, buildComponentPassV1 } from "./🟦️.ts";
import { componentInvocationArgumentsV1, componentPassInvocationArgumentsV1 } from "./📋️contract/🟦️.ts";
import { descriptorEmitterPinArgumentsV1 } from "../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";

/** 🧩️ Compiles and publishes precisely one authored plugin component through its original caller. */
class ComponentScript extends BundleScript {
 async run(args:string[]):Promise<void>{
  const component=componentInvocationArgumentsV1(args);
  const emitterPin=component.publishedEmitter===undefined?undefined:descriptorEmitterPinArgumentsV1(component.publishedEmitter,readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode,process.platform);
  const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);
  if(authority.sourceRoot!==this.repoRoot)await requireCheckoutSnapshotRootV1(authority.sourceRoot,this.repoRoot);
  const manifest=component.manifest,sourceManifest=checkoutSnapshotPathV1({root:authority.sourceRoot,origin:this.repoRoot},resolve(this.repoRoot,manifest)),metadata=(runtimeParseTomlV1(readFileSync(sourceManifest,"utf8")) as {package?:{metadata?:{component?:{package?:string}}}}).package?.metadata?.component?.package;
  if(!metadata?.startsWith("semio:"))throw new Error(`Not a plugin component manifest: ${manifest}`);
  const outcome=await buildComponentClosureV1(this.repoRoot,new Set([metadata.slice("semio:".length)]),{facet:component.facet,invocation:this.invocation,network:repositoryCargoNetworkV1(this.invocation,this.repoRoot),control:scriptCompilerAdmissionControlV1(this.invocation,"component:driver",0),freshLane: component.freshLane,...(emitterPin?{emitterPin}:{})});
  console.log(`[component] ${metadata}: built, described and materialized; report ${outcome.report}`);
 }
}

/** 🧩️ Compiles and publishes one release pass: the plugin components of one Cargo workspace in one Cargo invocation, through their original caller. It is the command of the graph task that realises the pass (`metadata.semio.release.passes[].task`). */
class ComponentPassScript extends BundleScript {
 async run(args:string[]):Promise<void>{
  const pass=componentPassInvocationArgumentsV1(args);
  const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);
  if(authority.sourceRoot!==this.repoRoot)await requireCheckoutSnapshotRootV1(authority.sourceRoot,this.repoRoot);
  const outcome=await buildComponentPassV1(this.repoRoot,pass,{facet:"browser",invocation:this.invocation,network:repositoryCargoNetworkV1(this.invocation,this.repoRoot),control:scriptCompilerAdmissionControlV1(this.invocation,"component:pass",0)});
  console.log(`[component-pass] ${pass.workspace}: ${outcome.staged.length} components built, described and materialized; report ${outcome.report}`);
 }
}
const router=new ScriptRouter(import.meta.dirname).register("component",ComponentScript).register("pass",ComponentPassScript);
if(isMainModuleV1(import.meta.url))await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original}));
