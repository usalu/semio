import assert from "node:assert/strict";
import { resolve } from "node:path";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const test = resolve(root, "🧪️tests/💾️media-export-and-natural-files/original-media-limit.json");
const fixture = await Bun.file(test).json();
const sender = await import(resolve(root, "🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts"));
const picker = await import(resolve(root, "🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts"));
const labels = await import(resolve(root, "🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts"));
const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "note", baseRevision: "3".repeat(64) };

for (const row of fixture.cases) {
  let reads = 0, finished = 0;
  const frames: string[] = [];
  const source = { name: fixture.name, type: "application/octet-stream", size: row.size,
    slice: (start: number, end: number) => ({ arrayBuffer: async () => { reads++; return new Uint8Array(end - start).buffer; } }) };
  const result = await picker.pickOriginalMedia({ kind: 1, maximumFileBytes: row.maximum, loan }, {
    current: () => true, cross: async (frame: { kind: string }) => { frames.push(frame.kind); },
  }, async () => [source], () => true, () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => { finished++; } })).catch((error: unknown) => error);
  assert.equal(finished, 1);
  if (row.outcome === "complete") {
    assert.equal(result, "complete");
    assert.equal(frames[0], "begin");
    assert.equal(frames.at(-1), "complete");
    assert.ok(reads > 0);
  } else {
    assert.ok(result instanceof sender.OriginalMediaReadRefusal);
    assert.equal(result.reason, "limit");
    assert.equal(result.maximumBytes, row.actualMaximum);
    assert.equal(picker.originalMediaFailureNoticeV1(result), "import-original-size-limit");
    assert.equal(picker.originalMediaFailureNoticeV1(result, false), "import-size-limit");
    assert.deepEqual(frames, ["cancel"]);
    assert.equal(reads, 0);
  }
}
for (const locale of ["en", "de"]) assert.equal(labels.documentTransferNoticeTextV1("import-original-size-limit", fixture.name, locale, 5133), fixture[locale]);
const unknown = labels.documentTransferNoticeTextV1("import-original-size-limit", fixture.name, "fr", 5133);
assert.ok(unknown.includes(fixture.en) && unknown.includes(fixture.de));
console.log(`PASS ${fixture.cases.length} sender boundaries and localized original-file feedback`);
