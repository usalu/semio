const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const crypto = require("node:crypto");

const [ticket, prepared, output] = process.argv.slice(2);
assert.ok(ticket && prepared && output);
assert.equal(path.dirname(path.resolve(output)), path.resolve(ticket, "🗑️generated"), "Review output belongs to the ticket");
const proposedEditor = path.join(output, "editor");
fs.mkdirSync(output, { recursive: false });
fs.mkdirSync(proposedEditor);

const routes = ["🦀️.rs", "guided-work.rs", "render-work.rs"];
const modules = [
  ["ifc-native-beam-resize.rs", "beam-resize.rs"],
  ["ifc-native-beam-affine.rs", "beam-affine.rs"],
  ["ifc-native-beam-resize-body.rs", "beam-resize-body.rs"],
  ["ifc-native-beam-resize-command-input.rs", "beam-resize-command-input.rs"],
  ["ifc-native-beam-resize-factory.rs", "beam-resize-factory.rs"],
  ["ifc-native-beam-resize-launch.rs", "beam-resize-launch.rs"],
  ["ifc-native-beam-resize-preview.rs", "beam-resize-preview.rs"],
  ["ifc-native-beam-resize-stage-build.rs", "beam-resize-stage-build.rs"],
  ["ifc-native-beam-resize-stage-input.rs", "beam-resize-stage-input.rs"],
  ["ifc-native-beam-resize-stage-owner.rs", "beam-resize-stage-owner.rs"],
  ["ifc-native-beam-resize-stage-producer.rs", "beam-resize-stage-producer.rs"],
  ["ifc-native-beam-resize-worker.rs", "beam-resize-work.rs"],
];
const fixtures = [
  "ifc-native-beam-affine-tests.rs",
  "ifc-native-beam-resize-preview-tests.rs",
  "ifc-native-beam-resize-tests.rs",
  "ifc-native-beam-resize-worker-tests.rs",
  "ifc-beam-section-cases.json",
  "ifc-native-beam-affine-cases.json",
  "ifc-native-beam-axis-cases.json",
  "ifc-native-beam-preview-cases.json",
  "ifc-native-beam-resize-authority-cases.json",
  "ifc-native-beam-resize-authority.schema.json",
  "ifc-native-beam-resize-draft-cases.json",
  "ifc-native-beam-resize-local-extents-cases.json",
  "ifc-native-beam-resize-stage-cases.json",
  "ifc-native-beam-resize-worker-cases.json",
];

const files = [
  ...routes.map(name => [path.join(prepared, name), name]),
  ...modules.map(([name, dest]) => [path.join(ticket, name), dest]),
  ...fixtures.map(name => [path.join(ticket, name), name]),
];
const leaf = (name) => {
  assert.equal(path.basename(name), name);
  return path.join(proposedEditor, name);
};
const sha256 = bytes => crypto.createHash("sha256").update(bytes).digest("hex");
const inventory = [];
for (const [source, name] of files) {
  const stat = fs.lstatSync(source);
  assert.ok(stat.isFile() && !stat.isSymbolicLink(), source);
  const bytes = fs.readFileSync(source);
  fs.writeFileSync(leaf(name), bytes, { flag: "wx" });
  inventory.push({ path: "editor/" + name, size: bytes.length, sha256: sha256(bytes) });
}

const packed = JSON.stringify({ version: 1, purpose: "ifc-native-beam-source-review", files: inventory }, null, 2) + "\n";
fs.writeFileSync(path.join(output, "inventory.json"), packed, { flag: "wx" });
console.log(JSON.stringify({ files: inventory.length, sha256: sha256(packed) }));
