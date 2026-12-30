/** 🧬 Guarded virtual source map for the isolated worker split. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,html,build,hash,updates as base} from "./ifc-step-worker-preview-portable.ts";
import {splitEditionSource} from "./ifc-step-split-version-overlay.ts";
import {splitBuildSource} from "./ifc-step-split-build-overlay.ts";
export {app,html,build,hash};
export const scope="ifc-step-worker-split";
export const updates=new Map(base),edition=join(dirname(app),"edition.ts");
updates.set(edition,splitEditionSource(updates.get(edition)!));
updates.set(build,splitBuildSource(readFileSync(build,"utf8")));
const expected=new Map([
 [app,"697e645b7ebf4eccd25a2984e361c1ed224a5e2c379a95c6942db7e58dd627e6"],
 [build,"f42423b68a94316575812e6b45151b621e08a2fdcbdf18f033c6574e5ce9e996"],
 [edition,"135588cea8d39e0d9f3f417db470f3f64fde91511db0828f501e8938a0dfcfb9"],
 [join(dirname(app),"edition-worker.ts"),"c29fda1217843e91397ac0e098767512769d603039096e729d3738c287a2ac18"],
 [join(dirname(app),"../🚪️io/geometry.ts"),"db51014c2fa0c8b3851a27dc0492601c1e23c8a8e4bbeb1d980c64036e46c201"],
]);
for(const [path,pin] of expected)assert.equal(hash(readFileSync(path)),pin,path);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
