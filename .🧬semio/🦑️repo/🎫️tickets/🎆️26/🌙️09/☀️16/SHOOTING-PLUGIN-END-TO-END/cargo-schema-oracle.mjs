import assert from "node:assert/strict";
import Ajv from "ajv";

const request = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/";
const schema = await Bun.file(request + "🧬️schema/🔣️.json").json();
const ajv = new Ajv({strict: false, allErrors: true});
const fixtures = await Bun.file(request + "🧪️tests/🔣️.json").json();
const validateCorpus = ajv.compile({...schema, $ref: "#/definitions/Fixture"});
assert.equal(validateCorpus(fixtures), true, JSON.stringify(validateCorpus.errors));
const validateRequest = ajv.compile(schema.definitions.Request);
for (const row of fixtures.arguments) {
    if (row.request !== null) assert.equal(validateRequest(row.request), true, row.name);
}
const options = schema.definitions.Configuration.const.options;
assert.equal(new Ajv({strict: true}).validate(schema.definitions.Policy.properties.options, options), true);
const capture = await Bun.file(request + "🧪️tests/release-capture.json").json();
const validateCapture = new Ajv({strict: true, allErrors: true}).compile(schema.definitions.ReleaseTransactionCapture);
for (const row of capture.cases) {
    const document = structuredClone(capture.document);
    if (row.names) for (const [i, name] of row.names.entries()) {
        document.artifacts[i].name = name;
        document.artifacts[i].path = "/target/release/" + name;
    }
    if (row.artifacts) document.artifacts.length = row.artifacts;
    if (row.sourceDigest) document.sourceDigest = row.sourceDigest;
    if (row.bytes) document.artifacts[0].bytes = row.bytes;
    assert.equal(validateCapture(document), row.accepted, row.name + " " + JSON.stringify(validateCapture.errors));
}
console.log(fixtures.arguments.length + " request rows, " + Object.keys(options).length + " option names and " + capture.cases.length + " capture cases agree with Ajv");
