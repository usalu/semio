import { strict as assert } from "node:assert";
import { currentDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🧪️tests/🧷️shell-wiring/🔣️.json" with { type: "json" };

for (const row of fixture.names) {
  const kept = row.kept.map(([documentId, name]) => ({ documentId: documentId!, name: name! }));
  const snapshot = structuredClone(kept);
  assert.equal(currentDocumentNameV1(kept, row.current, row.untitled, row.canKeepUnlisted), row.shown, row.name);
  assert.deepEqual(kept, snapshot, `Document display names must leave catalog names intact: ${row.name}`);
}
console.log(`${fixture.names.length} document display vectors passed`);
