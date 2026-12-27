#!/usr/bin/env repo
import {hasGeneratedCargoComponentV1,hasGeneratedCargoComponentLibraryV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧬️generated/🟨️.mjs";
import {describeOwnerArgumentsV1} from "./✍️authoring/🟦️.ts";
import { repositoryCargoNetworkV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {checkoutSnapshotPathV1,requireCheckoutSnapshotRootV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readFileSync,realpathSync } from "node:fs";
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
/** ✍️ Authors the released descriptor pair for the exact graph-owned component. */
class DescribeOwnerScript extends BundleScript {
 async run(args:string[]):Promise<void>{
  const manifest=args[1],authority=readNativeCallerAuthorityV1(this.invocation.capabilities);
  if(args.length!==2||args[0]!=="--manifest"||!manifest||manifest.split("/").some(part=>!part||part==="."||part===".."||/[\\:\u0000-\u001f\u007f]/u.test(part))||!manifest.endsWith("/Cargo.toml"))throw Error("Exact authored component manifest required");
  if(authority.repositoryRoot!==this.repoRoot||authority.originalRoot!==this.repoRoot||authority.sourceRoot!==this.repoRoot||authority.original.buildMode!=="release")throw Error("Live release Original required");
  const physical=realpathSync(this.repoRoot),file=resolve(this.repoRoot,manifest);if(realpathSync(file)!==resolve(physical,manifest))throw Error("Physical component manifest required");
  const authored=runtimeParseTomlV1(readFileSync(file,"utf8"));if(!hasGeneratedCargoComponentV1(authored)||!hasGeneratedCargoComponentLibraryV1(authored))throw Error("Authored cdylib component required");
  const {componentStageTargetV1}=await import("../../🖨️describe/🧩️component-stage/🟦️.ts"),target=componentStageTargetV1(this.repoRoot,file);
  const request=describeOwnerArgumentsV1({version:1,workspace:this.repoRoot,repositoryRoot:authority.repositoryRoot,originalRoot:authority.originalRoot,sourceRoot:authority.sourceRoot,mode:"release",manifest,cratePath:target.cratePath,pluginId:target.pluginId});
  const {ComponentsScript}=await import("../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts");await new ComponentsScript(this.root,this.repoRoot,this.invocation).run([...request]);
 }
}
const router=new ScriptRouter(import.meta.dirname).register("component",ComponentScript).register("pass",ComponentPassScript).register("describe-owner",DescribeOwnerScript);
if(isMainModuleV1(import.meta.url))await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original}));
