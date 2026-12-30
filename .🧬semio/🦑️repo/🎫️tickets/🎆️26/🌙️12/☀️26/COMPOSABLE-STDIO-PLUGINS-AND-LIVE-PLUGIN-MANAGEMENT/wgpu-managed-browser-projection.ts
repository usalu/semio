import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { deriveWgpuBrowserClosure, projectWgpuBrowserClosure } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🔭️browser-closure/🟦️.ts";
import { renderWgpuPackageArtifacts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🟦️.ts";
const repoRoot=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const taxonomyPath=join(repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json");
const beforeTaxonomy=readFileSync(taxonomyPath,"utf8");
const taxonomy=JSON.parse(beforeTaxonomy);
const contract=taxonomy.generatorContracts["wgpu-frame-worker"];
const profile=contract.packageGeneration.browserProfile;
const projectPath=join(repoRoot,profile.ownerPath,"📦️packages/🟦️typescript/📋️project.json");
const beforeProject=readFileSync(projectPath,"utf8");
const project=JSON.parse(beforeProject);
const producer="@semio-tech/framework-renderer-wgpu:generate-frame-worker";
const entry={
  id:"plugin-store-worker",
  sourceRelativePath:"👷️plugin-store-worker/🟦️.ts",
  outputRelativePath:"👷️plugin-store-worker/🤖️generated/🟨️.js",
  inclusion:"ignored",
};
const outputPath=profile.ownerPath+"/"+entry.outputRelativePath;
const existing=profile.entries.find((row:{id:string})=>row.id===entry.id);
if(existing)assert.deepEqual(existing,entry);
else profile.entries.push(entry);
if(!contract.outputRoots.some((row:{path:string})=>row.path===outputPath)){
  const current=contract.outputRoots.find((row:{producer?:{target:string}})=>row.producer?.target===producer);
  assert(current);
  contract.outputRoots.push({path:outputPath,inclusion:"ignored",producer:current.producer});
}
contract.outputRoots.sort((left:{path:string},right:{path:string})=>left.path<right.path?-1:left.path===right.path?0:1);
const closure=await deriveWgpuBrowserClosure(repoRoot,profile);
const {exactOwnerPath}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📦️package-projection-contracts/🟦️.ts");
const rejected=closure.modules.filter(path=>!exactOwnerPath(path)||!/[.](?:tsx?|m?js|json)$/u.test(path));
assert.deepEqual(rejected,[],"Browser closure includes unsupported path kinds");
const projected=projectWgpuBrowserClosure({taxonomy,project},closure);
const worker=await renderWgpuPackageArtifacts(repoRoot,{taxonomy:projected.taxonomy as never,producerTarget:producer});
assert.equal(worker.nodes.length,2);
const asset=worker.nodes.find(node=>node.path===outputPath);
assert(asset);
for (const producerTarget of ["@semio-tech/framework-renderer-wgpu:generate-browser-boot","@semio-tech/framework-renderer-wgpu:generate-renderer-boot"]) {
  const boot=await renderWgpuPackageArtifacts(repoRoot,{taxonomy:projected.taxonomy as never,producerTarget});
  assert.equal(boot.nodes.length,1,producerTarget);
}
if(Bun.argv.includes("--complete-package")||Bun.argv.includes("--materialize")) {
  const full=await renderWgpuPackageArtifacts(repoRoot,{taxonomy:projected.taxonomy as never});
  assert.equal(full.nodes.length,contract.outputRoots.length);
  console.log("The complete package authority returned "+full.nodes.length+" artifacts");
}
writeFileSync(new URL("./🗑️generated/wgpu-managed-plugin-store-worker.js",import.meta.url),asset.content);
if(Bun.argv.includes("--materialize")){
  assert.equal(readFileSync(taxonomyPath,"utf8"),beforeTaxonomy,"Taxonomy changed while deriving the browser closure");
  assert.equal(readFileSync(projectPath,"utf8"),beforeProject,"Project changed while deriving the browser closure");
  writeFileSync(taxonomyPath,JSON.stringify(projected.taxonomy,null,2)+String.fromCharCode(10));
  writeFileSync(projectPath,JSON.stringify(projected.project,null,2)+String.fromCharCode(10));
}
console.log("Verified real managed bundles for "+Object.keys(closure.entryInputs).join(", ")+" with "+closure.modules.length+" exact source modules");
