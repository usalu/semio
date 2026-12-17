const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path").posix;
const Ajv = require("ajv");

const contract = process.argv[2];
const read = name => JSON.parse(fs.readFileSync(path.join(contract, name), "utf8"));
const schema = new Ajv({ strict: true }).compile(read("🧬️schema/🔣️.json"));
const rows = read("🧪️tests/🔣️.json");
const root = "/repo/cut";
const digest = "1".repeat(64);

for (const row of rows) {
  const request = {
    version: 1,
    root: row.root ?? root,
    digest,
    manifest: row.manifest ?? "native/Cargo.toml",
    ...(row.extra ? { skipPrepare: true } : {}),
  };
  const schemaValid = schema(request);
  assert.equal(schemaValid, row.schema, row.id);

  const expected = path.resolve(request.root, request.manifest);
  const local = path.relative(root, expected);
  const canonicalRoot = path.isAbsolute(request.root) && path.normalize(request.root) === request.root;
  const canonicalManifest = local === request.manifest && local !== "" && !local.startsWith("../");
  const physical = row.physical ? path.join("/other", request.manifest) : expected;
  const heldRoot = row.heldRoot ? "/repo/other" : root;
  const heldDigest = row.heldDigest ? row.heldDigest.repeat(64) : digest;
  const accepted = schemaValid && canonicalRoot && canonicalManifest && physical === expected &&
    heldRoot === request.root && heldDigest === request.digest;
  assert.equal(accepted, row.accepted, row.id);
}
console.log(`Ajv and Node path verified ${rows.length} held Cargo check vectors`);
