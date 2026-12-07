/** 🔬️ Run the resident change client exclusion rule on reachable search subjects. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const src=path=>pathToFileURL(join(root,path)).href;
const {RESIDENT_EXCLUDES_V1}=await import(src("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/⌨️command/🟨️.mjs"));
const {changeRootExcludedV1}=await import(src("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts"));
const expected={
 "":false,
 ".git/refs/heads/main":true,
 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/EXAMPLE/🎫️ticket.json":true,
 "target/possible.rs":true,
 "__pycache__/possible.rs":true,
 "domains/component/source.rs":false,
};
const state={exclude:RESIDENT_EXCLUDES_V1};
const observations=Object.fromEntries(Object.keys(expected).map(path=>[path,changeRootExcludedV1(state,path,true)]));
assert.deepEqual(observations,expected);
console.log(JSON.stringify({workspaceRootAccepted:true,excludedDescendantsDespiteRootAcceptance:observations}));
