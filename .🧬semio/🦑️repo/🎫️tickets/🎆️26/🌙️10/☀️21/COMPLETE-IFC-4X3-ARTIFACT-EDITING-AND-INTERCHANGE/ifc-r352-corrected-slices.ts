/** 🧪 Runs both exact R352 replacement slices under one admission. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.argv[2]??"");
const correction=JSON.parse(await readFile(resolve(import.meta.dirname,"🗑️generated/ifc-r352-case-correction.json"),"utf8"));
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,correction.pin);
assert.equal(await browserSuiteFingerprint(),correction.corrected);
for(const slice of correction.slices){
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",
    resolve(import.meta.dirname,"ifc-browser-release-sweep.ts"),directory,slice,correction.pin],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
  assert.equal(await child.exited,0,"Exact corrected slice "+slice+" did not pass");
}
assert.equal(await browserSuiteFingerprint(),correction.corrected);
console.log(JSON.stringify({version:1,directory,pin:correction.pin,caseManifest:correction.corrected,slices:correction.slices}));
