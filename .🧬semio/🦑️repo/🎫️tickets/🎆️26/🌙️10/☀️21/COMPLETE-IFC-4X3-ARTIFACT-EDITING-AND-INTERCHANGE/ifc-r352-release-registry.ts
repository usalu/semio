/** 🧰 Advances the release registry only after the previous exact sweep is complete. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,renameSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";

const root=import.meta.dirname,output=resolve(root,"🗑️generated");
const [previous,expected]=process.argv.slice(2);
assert.match(previous??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
assert.match(expected??"",/^[0-9a-f]{64}$/u);
const status=JSON.parse(readFileSync(resolve(".cache/f/runs",previous,"run.json"),"utf8"));
assert.equal(status.state,"finished");
assert.equal(status.exitCode,0);
const file=resolve(root,"ifc-browser-suite.json");
const existing=readFileSync(file);
const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(existing),expected);
const suite=JSON.parse(existing.toString("utf8"));
assert.equal(suite.files.length,388);
const newCases=[
  "ifc4-column-decimal.test.ts","ifc4-column-decimal-browser.test.ts",
  "ifc4-preview-length-browser.test.ts","ifc4-rail-inch-independent.test.ts",
  "ifc4-rail-inch-browser.test.ts",
];
for(const name of newCases) {
  assert.ok(!suite.files.includes(name));
  assert.ok(readFileSync(resolve(root,name)).length);
}
const current=resolve(root,"ifc-depth-inspection-browser.test.ts");
const correction=resolve(root,"ifc-depth-inspection-canonical-browser.test.ts");
const before=readFileSync(current,"utf8");
const after=readFileSync(correction,"utf8");
assert.equal(after,before.replace("Extrusionstiefe: .5 m","Extrusionstiefe: 0.5 m").replace("Extrusion depth: .5 m","Extrusion depth: 0.5 m"));
assert.notEqual(before,after);
writeFileSync(resolve(output,"ifc-browser-suite-r348.json"),existing,{flag:"wx"});
writeFileSync(resolve(output,"ifc-depth-inspection-browser-r348.test.ts"),before,{flag:"wx"});
const next=JSON.stringify({...suite,files:[...suite.files,...newCases]},null,2)+"\n";
const stagedRegistry=resolve(output,"ifc-r352-suite-next.json");
const stagedCase=resolve(output,"ifc-r352-depth-browser-next.ts");
writeFileSync(stagedRegistry,next,{flag:"wx"});
writeFileSync(stagedCase,after,{flag:"wx"});
assert.equal(hash(readFileSync(file)),expected);
assert.equal(readFileSync(current,"utf8"),before);
renameSync(stagedCase,current);
renameSync(stagedRegistry,file);
console.log(JSON.stringify({files:suite.files.length+newCases.length,registry:hash(next)}));
