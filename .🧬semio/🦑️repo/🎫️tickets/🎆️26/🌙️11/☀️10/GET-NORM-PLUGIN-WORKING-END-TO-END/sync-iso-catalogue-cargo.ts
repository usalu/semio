#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {BundleScript,createIssuedResourceControlV1,receiveScriptProcessInvocation,runScriptMain,scriptInvocationEnvironment,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {discoverCargoWorkspaces} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withRepositoryCargoPreparationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {parseCargoPreparationStorageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/📦️storage/🟦️.ts";
import {runNativeDependencyToolV1,runPreparedCargoDependencyPairV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";

/** 🎯️ Synchronizes the three discovered ISO catalogue Cargo owners through the normal admitted pair. */
class HubCargoSync extends BundleScript{
 async run(args:string[]):Promise<void>{
  assert.equal(args.length,0);const root=this.repoRoot,manifests=["✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.toml","✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.toml","✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.toml"],project=JSON.parse(await readFile(join(root,"📋️project.json"),"utf8"));
  assert.equal(project.name,"workspace");assert.equal(project.targets?.["deps-cargo"]?.options?.command,"repo \"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts\" sync cargo");
  for(const manifest of manifests){if(manifest.endsWith("/🏭️bridge/Cargo.toml")){const original=await readFile(join(root,manifest),"utf8");assert.match(original,/\[workspace\]/u);assert.ok(original.includes("name = \"semio-norm-mutation-bridge\""));}else assert.ok(discoverCargoWorkspaces(root).some(owner=>owner.manifest===manifest));}
  const control=createIssuedResourceControlV1(this.invocation,"native:hub-cargo",0);
  await withRepositoryCargoPreparationV1(root,root,this.invocation,control,scriptInvocationEnvironment(this.invocation,process.env),async(environment,phase)=>{
   for(const manifest of manifests){if(manifest.endsWith("/🏭️bridge/Cargo.toml")){const original=await readFile(join(root,manifest),"utf8");assert.match(original,/\[workspace\]/u);assert.ok(original.includes("name = \"semio-norm-mutation-bridge\""));}else assert.ok(discoverCargoWorkspaces(root).some(owner=>owner.manifest===manifest));}
   const storage=parseCargoPreparationStorageV1(JSON.parse(environment.SEMIO_CARGO_PREPARATION_STORAGE!));
   for(const manifest of manifests)await runPreparedCargoDependencyPairV1(root,manifest,this.invocation,storage,runNativeDependencyToolV1,phase);
  });
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("sync",HubCargoSync),{invocation}));
