#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {BundleScript,createIssuedResourceControlV1,receiveScriptProcessInvocation,runScriptMain,scriptInvocationEnvironment,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {discoverCargoWorkspaces} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withRepositoryCargoPreparationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {parseCargoPreparationStorageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/📦️storage/🟦️.ts";
import {runNativeDependencyToolV1,runPreparedCargoDependencyPairV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";

/** 🎯️ Synchronizes only the discovered DIN 4108 Cargo owner through the normal admitted pair. */
class Din4108CargoSync extends BundleScript{
 async run(args:string[]):Promise<void>{
  assert.equal(args.length,0);const root=this.repoRoot,manifest="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml",project=JSON.parse(await readFile(join(root,"📋️project.json"),"utf8"));
  assert.equal(project.name,"workspace");assert.equal(project.targets?.["deps-cargo"]?.options?.command,"repo \"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts\" sync cargo");
  assert.ok(discoverCargoWorkspaces(root).some(owner=>owner.manifest===manifest));
  const control=createIssuedResourceControlV1(this.invocation,"native:din4108-cargo",0);
  await withRepositoryCargoPreparationV1(root,root,this.invocation,control,scriptInvocationEnvironment(this.invocation,process.env),async(environment,phase)=>{
   assert.ok(discoverCargoWorkspaces(root).some(owner=>owner.manifest===manifest));
   const storage=parseCargoPreparationStorageV1(JSON.parse(environment.SEMIO_CARGO_PREPARATION_STORAGE!));
   await runPreparedCargoDependencyPairV1(root,manifest,this.invocation,storage,runNativeDependencyToolV1,phase);
  });
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("sync",Din4108CargoSync),{invocation}));
