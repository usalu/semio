const fs = require("node:fs");
const crypto = require("node:crypto");
const path = require("node:path");
const Ajv = require("ajv");
const assert = require("node:assert/strict");
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, name), "utf8"));
const roster = read("wfc-factory-roster-cases.json");
const validate = new Ajv().compile(read("wfc-factory-roster.schema.json"));
assert.ok(validate(roster), JSON.stringify(validate.errors));
const bad = structuredClone(roster); bad.artifacts[0].apps.pop(); assert.equal(validate(bad), false);
const descriptorPath = process.argv[2];
assert.ok(descriptorPath, "pass the previously verified descriptor path");
const bytes = fs.readFileSync(descriptorPath);
assert.equal(crypto.createHash("sha256").update(bytes).digest("hex"), "04e9bcf8e59e02b05e4882aadb0e3f9f1bcd881f046dabf8b9bf82cede5aa28c");
const descriptor = JSON.parse(bytes);
const services = descriptor.contributions.inferenceServices;
const apps = descriptor.manifest.apps.map(app => app.id).sort();
const rows = roster.artifacts;
assert.equal(new Set(rows.map(row => row.kind)).size, 5);
assert.deepEqual(rows.flatMap(row => row.apps).sort(), apps);
for (const row of rows) {
 assert.equal(row.kind, row.schema);
 assert.deepEqual(row.apps, [`${row.kind}@1/*#editor`, `${row.kind}@1/*#viewer`]);
 assert.equal(services.filter(service => service.artifactKind === row.kind && service.artifactSchema === row.schema && service.artifactSchemaVersion === row.version).length, 1);
}
console.log("Ajv roster and pinned descriptor identities agree; malformed roster rejected");
