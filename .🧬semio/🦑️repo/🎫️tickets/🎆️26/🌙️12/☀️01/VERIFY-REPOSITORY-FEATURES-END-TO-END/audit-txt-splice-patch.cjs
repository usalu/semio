const assert = require("node:assert/strict");
const fs = require("node:fs");
const diff = require("diff");
const path = require("node:path");
const root = process.cwd();
const corpus = path.join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/✂️splice-text/🔣️.json");
let count = 0;
for (const row of JSON.parse(fs.readFileSync(corpus, "utf8")).cases) {
  if (row.after === null) continue;
  const body = Array.from(row.before);
  let position = 0;
  let result = "";
  for (const edit of row.splices) {
    result += body.slice(position, edit.offset).join("") + edit.insert;
    position = edit.offset + edit.delete;
  }
  result += body.slice(position).join("");
  assert.equal(result, row.after, row.id);
  assert.equal(diff.applyPatch(row.before, diff.createPatch(row.id, row.before, result)), row.after, row.id);
  count++;
}
console.log(`${count} neutral text splices match JS scalar edits and jsdiff patch round trips`);
