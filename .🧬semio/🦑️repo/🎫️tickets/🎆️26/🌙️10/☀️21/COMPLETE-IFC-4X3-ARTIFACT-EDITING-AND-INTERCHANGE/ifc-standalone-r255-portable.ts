import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {multiForkUpdates} from "./ifc2x3-multiple-forks-r252-overlay.ts";
import {source as visibilityFocus} from "./ifc-visibility-focus-overlay.ts";
import {source as isolationFocus} from "./ifc-isolation-focus-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-local-copies-and-viewport-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
for(const [file,pin] of [
 ["ifc2x3-multiple-forks-r252-overlay.ts","be990c3f21fb89f17b840a98fd369eb5b2d68e5db972040a778ae59ef8dd3c48"],
 ["ifc2x3-multiple-forks-batched-source.ts","ea9bd3ac772cc9044f77667c6269d1e61ca21633543cbe01602187769fb203c2"],
 ["ifc-visibility-focus-overlay.ts","478aaf2b19cf6791e23b0dc91752c0f3c0d6eba20b2cd152310f9aec240d84f0"],
 ["ifc-isolation-focus-overlay.ts","60648ea533290e839fc9f9fdedc8c2ce60d919266f4c5aecfb68310ef65210ea"]
] as const)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),pin);
const original=readFileSync(app,"utf8");
assert.equal(hash(original),"b634f73513e71a0d0207d2afcaf6f1c25ae353dd934a7ce094f76003df2ff812");
const visible=visibilityFocus(original),isolated=isolationFocus(original);
assert.equal(hash(visible),"b116d2160adef1872e5e6162ff2138985b60a3ab5d12f26170671a27b0183edf");
assert.equal(hash(isolated),"367a3202a7b421ef41f0de7be0c14b39488a2ac707ff3b21f3df4e0cbf7261ce");
const result=visibilityFocus(isolated);
assert.equal(result,isolationFocus(visible));
export const updates=multiForkUpdates();
const pins=new Map([
 ["name-owner.ts","946880ceb74bf3f4fbb1642eb44579c6d92ba58c5ed6f0e694f8de10c7888100"],
 ["edition-worker.ts","0df1315807cf7a1849eb4aedf30a99e003c6b5b0a1b1dbdd616a5a9d8e6c2933"],
 ["earlier-property-panel.ts","ee05c310b912d4f7cd91a038a10cdc8f3700fa74b9083e584fb5184fe355ef2b"],
 ["earlier-fork-source-plan.ts","f3714b2beaf9e804c1312102549f071f48cb01c63c677cf4a016e2a3a7a1a5f0"]
]);
assert.equal(updates.size,pins.size);
for(const [path,value] of updates)assert.equal(hash(value),pins.get(relative(dirname(path),path)));
updates.set(app,result);
export const plan=[...updates].map(([path,updated])=>({file:relative(process.cwd(),path).replaceAll("\\","/"),before:hash(readFileSync(path)),after:hash(updated),bytes:Buffer.byteLength(updated)}));
