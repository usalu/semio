/** 🧪 Checks the Warden process boundary and its live loop exports. */
import { strict as assert } from "node:assert";
import { join, resolve } from "node:path";
const root=resolve(import.meta.dir,"../../../../../../.."), base=join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden");
const api=await import(join(base,"📖️process/🟦️.ts"));
const loop=await import(join(base,"🔁️loop/🟦️.ts"));
const contract=await import(join(base,"🟦️.ts"));
assert.equal(api.hostWardenDirectoryV1("/sample"),join("/sample",contract.HOST_WARDEN_POLICY_V1.directory));
assert.deepEqual(api.wardenLocaleV1("darwin"),{LC_ALL:contract.HOST_WARDEN_TABLE_V1.locale.darwin});
assert.equal(api.wardenProcessStartV1(process.pid),loop.wardenProcessStartV1(process.pid));
assert.notEqual(api.wardenProcessStartV1(process.pid),"");
assert.equal(api.wardenProcessStoppedV1(process.pid),false);
assert.equal(loop.hostWardenDirectoryV1("/sample"),api.hostWardenDirectoryV1("/sample"));
assert.ok(contract.HOST_WARDEN_SOURCES_V1.includes("../📖️process/🟦️.ts"));
assert.match(loop.hostWardenCodeDigestV1(),/^[a-f0-9]{16}$/);
console.log("Warden process import smoke passed");
