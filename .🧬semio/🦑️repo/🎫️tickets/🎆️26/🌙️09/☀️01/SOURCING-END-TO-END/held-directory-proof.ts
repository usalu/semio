import { mkdtempSync, mkdirSync, rmSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { strict as assert } from "node:assert";
import { parseModuleDirectories, moduleDirectoryName } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { registryModuleDirectories } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { stagedComponentFacts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts";
const fixture=JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🧪️tests/held-directory.json"),"utf8"));
const root=mkdtempSync(join(import.meta.dir,"🗑️generated/held-directory-"));
const previous=process.env.SEMIO_PLUGIN_CATALOG;
process.env.SEMIO_PLUGIN_CATALOG=join(root,"wrong-catalog");
try {
 const dirs=parseModuleDirectories({version:1,modules:fixture.entries});
 mkdirSync(join(root,fixture.entries[0].directoryName));
 assert.equal(stagedComponentFacts(root,fixture.selected,root,dirs).directoryPresent,true);
 assert.equal(moduleDirectoryName(fixture.selected,dirs),fixture.entries[0].directoryName);
 assert.throws(()=>stagedComponentFacts(root,fixture.unknown,root,dirs));
 assert.throws(()=>registryModuleDirectories([...dirs,dirs[0]]));
 console.log("held projection: staged lookup, unknown and duplicate refusal passed");
} finally { if(previous===undefined)delete process.env.SEMIO_PLUGIN_CATALOG;else process.env.SEMIO_PLUGIN_CATALOG=previous;rmSync(root,{recursive:true,force:true}); }
