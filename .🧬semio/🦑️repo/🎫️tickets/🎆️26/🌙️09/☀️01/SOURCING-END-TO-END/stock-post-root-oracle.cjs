const fs = require("node:fs"), path = require("node:path"), assert = require("node:assert/strict"), Ajv = require("ajv");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "stock-post-root-neutral.json"), "utf8"));
const validate = new Ajv().compile({type:"object",required:["post"],properties:{post:{type:"number"}}});
for (const row of fixture.cases) assert.equal(validate(row.stage), row.valid);
assert.equal(fixture.before.value,0); assert.equal(fixture.after.value,fixture.cases[1].stage.post);
console.log(`validated ${fixture.cases.length} stage cases with Ajv`);
