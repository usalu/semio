import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deriveWgpuBrowserClosure, checkWgpuBrowserClosure, generateWgpuBrowserClosure } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🔭️browser-closure/🟦️.ts";
const repoRoot=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const taxonomyPath=join(repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json");
const taxonomy=JSON.parse(await readFile(taxonomyPath,"utf8"));
const current=taxonomy.generatorContracts["wgpu-frame-worker"].packageGeneration.browserProfile;
const bootOnly=Bun.argv.includes("--boot-only"), workerOnly=Bun.argv.includes("--worker-only");
assert(!(bootOnly&&workerOnly) && (!(bootOnly||workerOnly)||!Bun.argv.includes("--refresh")), "Only the complete browser closure can refresh source declarations");
const entries=current.entries.filter((entry:{id:string})=>bootOnly?entry.id!=="frame-worker":workerOnly?entry.id==="frame-worker":true);
const derived=await deriveWgpuBrowserClosure(repoRoot,{...current,entries});
const present=new Set(current.sourceModulePaths), reachable=new Set(derived.modules);
const added=derived.modules.filter(path=>!present.has(path));
const removed=bootOnly||workerOnly?[]:current.sourceModulePaths.filter((path:string)=>!reachable.has(path));
for(const path of derived.modules) assert(!path.startsWith("../") && !path.includes("/node_modules/"),path);
console.log(JSON.stringify({added,removed,addedExports:Object.fromEntries(Object.entries(derived.workspaceImports).filter(([id])=>!(id in current.workspaceImports))),entrySizes:Object.fromEntries(Object.entries(derived.entryInputs).map(([id,paths])=>[id,paths.length]))},null,2));
if(Bun.argv.includes("--refresh")) {
  const change=await generateWgpuBrowserClosure(repoRoot);
  console.log(JSON.stringify(change));
  await checkWgpuBrowserClosure(repoRoot);
}
