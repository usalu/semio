const { readFileSync } = require("node:fs");
const { dirname, join } = require("node:path");
const { createHash } = require("node:crypto");
const Ajv = require("ajv");
const readJson = path => JSON.parse(readFileSync(path, "utf8"));
const fixtures = readJson(join(__dirname, "fleet-cli-policy-preflight.cases.json"));
const schema = readJson(join(__dirname, "fleet-cli-policy-preflight.schema.json"));
const validate = new Ajv().compile(schema);
if (!validate(fixtures)) throw Error(JSON.stringify(validate.errors));
const planPath = process.argv[2];
const plan = readJson(planPath);
if (plan.records.length !== fixtures.cases.length) throw Error("capsule test count differs");
for (const [index, { file, binaryDigest }] of plan.records.entries()) {
  const blob = readFileSync(join(dirname(planPath), file));
  let decision = "pass";
  if (createHash("sha256").update(blob).digest("hex") !== binaryDigest) {
    decision = "binary-digest-mismatch";
  } else {
    const documents = blob.toString("utf8").split("\0").filter(Boolean);
    for (const author of plan.authors) {
      const expected = JSON.parse(author);
      const group = documents.filter(doc => JSON.parse(doc).description === expected.description);
      if (group.length === 0) { decision = "no-embedded-policy"; break; }
      if (group.some(doc => doc !== author)) { decision = "embedded-policy-mismatch"; break; }
    }
  }
  if (decision !== fixtures.cases[index].expected) throw Error(fixtures.cases[index].name + " " + decision);
}
console.log("Node/Ajv independent capsule check passed " + fixtures.cases.length + " cases");
