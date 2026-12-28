const fs = require("node:fs"), crypto = require("node:crypto"), path = require("node:path"), assert = require("node:assert/strict");
const base = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture = JSON.parse(fs.readFileSync(path.join(base, "✏️editor/🧪️tests/🧫️fixtures/catalog-closure.json")));
for (const [file, key] of [["📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio", "forestCatalogId"], ["📚️examples/🏢️nakagin-capsule/🖼️assets/🏢️nakagin-capsule/🗣️.dsl.semio", "capsuleCatalogId"]]) {
  const source = fs.readFileSync(path.join(base, file), "utf8");
  const rows = source.match(/vortex-kind-extra [^{]+\{([\s\S]*?)\}/)[1].trim().split("\n").map(row => row.trim().split(/\s+/));
  const types = rows.map(([id, name]) => ({ id, name, category: "vortex-kind" }));
  const id = "catalog-" + crypto.createHash("sha256").update(JSON.stringify(types)).digest("hex").slice(0, 16);
  assert.equal(id, fixture[key]);
  assert.ok(source.includes(`catalog=child_id=${id} target=artifact-id=${id} artifact-kind=s.stdio.semio standard=v1 subset=kit`));
  console.log(key, id, rows.length);
}
