/** 🏷️ Authenticates two independently emitted standalone IFC site packages. */
import assert from "node:assert/strict";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join,resolve,sep} from "node:path";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const [a,b,out]=process.argv.slice(2);
assert.ok(a&&b&&out&&resolve(out).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const [first,second]=await Promise.all([inspectStandaloneIfcPages(a),inspectStandaloneIfcPages(b)]);
assert.equal(first.manifest,second.manifest);
await mkdir(out);
for(const row of first.files){
  const payload=await readFile(join(a,row.path));
  assert.deepEqual(payload,await readFile(join(b,row.path)),row.path);
  await writeFile(join(out,row.path),payload,{flag:"wx"});
}
await writeFile(join(out,".ifc-poc.json"),first.manifest,{flag:"wx"});
await readPinnedStandaloneIfcSite(out,first.sha256);
console.log(JSON.stringify({pin:first.sha256,files:first.files.length,bytes:first.bytes}));
