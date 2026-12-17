// 🎛️ Run the dashboard’s neutral control messages through an independent Draft 7 validator.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const Ajv = require("ajv");
const read = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const [schema, fixtures] = process.argv.slice(2).map(read);
const validate = new Ajv({ strict: false }).compile(schema);
const relevant = (item) => item.type.startsWith("task_action") || item.type === "stop";
let count = 0;
for (const [key, expected] of [["valid", true], ["invalid", false]]) {
    for (const item of fixtures[key].filter(relevant)) {
        assert.equal(validate(item), expected, JSON.stringify(item));
        count++;
    }
}
assert.equal(count, 11);
console.log(`Ajv draft-07 matched ${count} guarded task action wire vectors`);
