import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const [root, relative] = process.argv.slice(2);
const read = (name:string) => JSON.parse(readFileSync(resolve(root,relative,name),"utf8"));
const Ajv = require(resolve(root,"node_modules/ajv/dist/ajv.js")).default;
const validate = new Ajv().compile(read("🧭️invocation/🗓️schedule/🔑️identity/🧬️schema/🔣️.json"));
const rows = read("🗓️scheduler/🧪️tests/🛫️single-flight/key-os-arguments.json");
const keys = new Set();
for (const row of rows) {
    const input = [["capacity","run","--","child",row.literal],"checkout"];
    assert(validate(input));
    assert.equal(row.key,"capacity run#"+createHash("sha256").update(JSON.stringify(input)).digest("hex"));
    keys.add(row.key);
}
assert.equal(keys.size, rows.length);
for (const invalid of [{unixBytes:[256]}, {windowsWide:[65536]}, {unixBytes:[-1]}, {unixBytes:[254],windowsWide:[55296]}, {}]) {
    assert.equal(validate([[invalid],"checkout"]), false);
}
console.log(JSON.stringify({distinct:keys.size, rejected:5}));
