const fs = require("node:fs");
const assert = require("node:assert/strict");
const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/";
const read = file => fs.readFileSync(editor + file, "utf8");
const index = read("🖼️page/🗂️index/🦀️.rs");
const controls = read("🖼️page/🧭️view-controls/🦀️.rs");
const work = read("🫧️transient/🧵️work/🦀️.rs");
const actions = read("🖼️page/🎬️actions/🦀️.rs");

assert.match(index, /\*instance == source.instance && document == source.document && \*revision == source.revision/);
assert.match(work, /revision: operation.canonical_base_revision/);
assert.match(work, /page::select_find_hit\(&view, hits\)/);
assert.match(controls, /hits.get\(view.active.unwrap_or\(0\)\)/);
assert.match(controls, /insert\("object", text\(hit.object.as_ref\(\)\)\?\)\?/);
assert.match(actions, /revision.as_bytes\(\) == revision_bytes\(operation\)/);

const { cases } = require("./find-active-revision-vectors.json");
for (const vector of cases) {
    const ordinal = vector.active ?? 0;
    assert.equal(vector.current[ordinal] ?? null, vector.previous, vector.id);
    assert.equal(vector.sameRevision ? vector.shown[ordinal] ?? null : null, vector.expected, vector.id);
}
console.log(cases.length + " active-index revision cases passed");
