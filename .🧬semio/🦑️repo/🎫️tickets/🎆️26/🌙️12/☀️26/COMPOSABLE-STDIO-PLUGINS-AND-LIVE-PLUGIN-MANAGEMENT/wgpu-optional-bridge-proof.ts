import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import { pluginHandleForBridge } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts";
const dependencies=[{pluginId:"required",version:"=1.0.0"},{pluginId:"optional",version:"=1.0.0",activation:"on-demand"}];
const manifest={pluginId:"fixture",version:"1.0.0",dependencies};
const handle={manifest,packageId:"semio:fixture",componentSha256:"a".repeat(64)};
const bridge=pluginHandleForBridge(handle as never);
const db=new Database(":memory:");
try {
 const oracle=db.query("select json_extract(value, '$.pluginId') as id from json_each(?) where coalesce(json_extract(value, '$.activation'), '') <> 'on-demand' order by key");
 assert.deepEqual(JSON.parse(bridge.manifest()).dependencies.map((row:any)=>row.pluginId),oracle.all(JSON.stringify(dependencies)).map((row:any)=>row.id));
 assert.deepEqual(JSON.parse(bridge.manifest()).dependencies,[dependencies[0]]);
} finally {db.close();}
assert.deepEqual(handle.manifest.dependencies,dependencies);
assert.equal(JSON.parse(bridge.packageIdentity()).packageId,"semio:fixture");
console.log("required-only bridge projection preserves the original exact manifest and package ownership");
