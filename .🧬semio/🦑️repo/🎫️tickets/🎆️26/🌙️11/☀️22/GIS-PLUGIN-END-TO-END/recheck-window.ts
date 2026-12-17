import {strict as assert} from "node:assert";
import {withNativeRecheckWindowV1,nativeRecheckWindowV1,createNativePhysicalGateV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📡️roster/🟦️.ts";
await withNativeRecheckWindowV1(async()=>{const gate=createNativePhysicalGateV1(()=>0);await gate.run(nativeRecheckWindowV1(),()=>{},async()=>{});await gate.run(nativeRecheckWindowV1(),()=>{},async()=>{});assert.equal(gate.fulls(),2);});
assert.throws(()=>withNativeRecheckWindowV1(async()=>{},500));
const failure=Object.freeze(Error("abort"));assert.equal(await withNativeRecheckWindowV1(async()=>{throw failure;}).catch(error=>error),failure);
