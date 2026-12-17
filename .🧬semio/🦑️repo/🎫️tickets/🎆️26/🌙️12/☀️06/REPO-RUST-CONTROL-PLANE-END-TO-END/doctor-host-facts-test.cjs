const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const Ajv = require("ajv");

const root = process.argv[2];
const schema = JSON.parse(readFileSync(join(root, "🧬️schema", "🔣️.json"), "utf8"));
const rows = JSON.parse(readFileSync(join(__dirname, "doctor-host-facts-vectors.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile({
  definitions: schema.definitions,
  $ref: "#/definitions/Facts",
});
const base = { version: 1, atMs: 0, platform: "darwin", probes: [] };
for (const row of rows) {
  assert.equal(validate({ ...base, ...row.sections }), row.accepted, row.id);
  if (!row.accepted) {
    assert(validate.errors.some(error => error.keyword === "additionalProperties"
      && error.params.additionalProperty === "diskArbitration"), row.id);
  }
}

const rust = readFileSync(join(root, "🔎️probes", "🦀️.rs"), "utf8");
const declaration = rust.match(/fn host_daemon_probe\b[\s\S]*?\n\}/)?.[0];
assert(declaration);
assert.match(rust, /Probe \{ area: "host", phase: 2, read: host_daemon_probe \}/);
const sections = Array.from(declaration.matchAll(/\("([A-Za-z]+)", (?:facts|rate)\)/g), match => match[1]);
assert.deepEqual(sections, Object.keys(rows.find(row => row.id === "event-daemons-and-change-rate").sections));
assert.doesNotMatch(rust, /disk[_-]arbitration|diskArbitration/);
console.log(`${rows.length} shared host Facts vectors passed Ajv and native route sections matched`);
