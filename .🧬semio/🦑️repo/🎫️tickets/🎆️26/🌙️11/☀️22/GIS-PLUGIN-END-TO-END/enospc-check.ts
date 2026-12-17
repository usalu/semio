import {strict as assert} from "node:assert";
import {withEnospcReliefV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";
import {NativeBuildReserveShortfallV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";
let writes=0,reclaims=0;
const failure=new NativeBuildReserveShortfallV1(3,4);
assert.equal(await withEnospcReliefV1(async()=>{writes++;throw failure;},async()=>{reclaims++;return 1;},{needBytes:1}).catch(error=>error),failure);
assert.equal(writes,1);assert.equal(reclaims,0);
assert.equal(await withEnospcReliefV1(async()=>{if(++writes===2)throw Object.assign(new Error(),{code:"ENOSPC"});return "ok";},async()=>{reclaims++;return 1;},{needBytes:1}),"ok");
assert.equal(reclaims,1);assert.equal(writes,3);
