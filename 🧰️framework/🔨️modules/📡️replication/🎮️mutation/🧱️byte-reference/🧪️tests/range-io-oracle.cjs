const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const _ = require("lodash");
const rows = JSON.parse(fs.readFileSync(path.join(__dirname, "🧫️fixtures/range-io.json")));
function blobs(offset, size, level, from, to) {
  if (from >= offset + size || to <= offset) return [];
  if (level === 0) return [{ node: false, bytes: size }];
  const span = 65536 * 2048 ** (level - 1);
  const count = Math.ceil(size / span);
  return [{ node: true, bytes: count * 32 }, ..._.flatMap(_.range(count), i =>
    blobs(offset + i * span, Math.min(span, size - i * span), level - 1, from, to))];
}
for (const row of rows) {
  const level = row.size <= 65536 ? 0 : row.size <= 134217728 ? 1 : 2;
  const list = row.from === row.to ? [] : blobs(0, row.size, level, row.from, row.to);
  assert.equal(_.sumBy(list, x => x.node ? 1 : 0), row.nodes);
  assert.equal(_.sumBy(list, x => x.node ? 0 : 1), row.chunks);
  assert.equal(_.sumBy(list, "bytes"), row.inputBytes);
  assert.equal(_.maxBy(list, "bytes")?.bytes ?? 0, row.maximumBlobBytes);
  assert.equal(row.to - row.from, row.outputBytes);
}
console.log(`lodash recursive traversal: ${rows.length} vectors passed`);
