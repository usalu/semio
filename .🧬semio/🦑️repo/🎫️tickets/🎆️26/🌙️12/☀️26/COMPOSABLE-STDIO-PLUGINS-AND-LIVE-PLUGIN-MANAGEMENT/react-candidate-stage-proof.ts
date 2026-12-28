import assert from "node:assert/strict";
import {mock} from "bun:test";
let prepared:any=null; let duringPrepare=()=>{};
mock.module("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx",()=>({preparePluginModuleResilient:async()=>{duringPrepare();return prepared}}));
mock.module("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts",()=>({
  capturePreparedPluginModuleBatchV1: (rows: {publish:()=>void}[]) => ({publish:()=>rows.forEach(row=>row.publish())})
}));
const {stagePluginReplacementV1,captureStagedPluginReplacementBatchV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/staged-replacement.ts");
let disposed=0,published=0;
const source={acquireModule:async()=>({moduleUrl:"fixture",rebuiltAt:1})};
const candidate=()=>({handle:{dispose:async()=>{disposed++}},publish:()=>{published++}});
prepared=candidate();let staged=await stagePluginReplacementV1(source,"a",undefined,new AbortController().signal);assert.equal(published,0);assert.equal(disposed,0);await staged.dispose();await staged.dispose();assert.equal(disposed,1);assert.throws(()=>captureStagedPluginReplacementBatchV1([staged],[undefined]));assert.equal(published,0);
prepared=candidate();staged=await stagePluginReplacementV1(source,"a",undefined,new AbortController().signal);const batch=captureStagedPluginReplacementBatchV1([staged],[undefined]);batch.publish();assert.equal(published,1);await staged.dispose();assert.equal(disposed,1);assert.throws(()=>batch.publish());
let abort=new AbortController();prepared=candidate();const aborting={acquireModule:async()=>{abort.abort();return {moduleUrl:"fixture",rebuiltAt:1}}};await assert.rejects(stagePluginReplacementV1(aborting,"a",undefined,abort.signal));assert.equal(disposed,1);
abort=new AbortController();prepared=candidate();duringPrepare=()=>abort.abort();await assert.rejects(stagePluginReplacementV1(source,"a",undefined,abort.signal));assert.equal(disposed,2);
console.log("PASS staged replacement owns cancellation, disposal and one-time publication");
