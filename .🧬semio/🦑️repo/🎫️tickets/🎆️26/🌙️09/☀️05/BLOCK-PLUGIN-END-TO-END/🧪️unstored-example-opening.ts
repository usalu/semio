import assert from "node:assert/strict";
import { resolve } from "node:path";
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
const { documentsForShellV1 } = await import(resolve(owner));
for (const state of ["applied", "refused", "cancelled"]) {
  const documents = documentsForShellV1({});
  const switching = documents.documentSwitchesV1.begin("Example");
  const started = Promise.withResolvers<void>();
  const completed = Promise.withResolvers<string>();
  const transaction = documents.replaceBrowserDocumentV1("Example", () => {
    started.resolve();
    return completed.promise;
  }, (result: string) => result === "applied");
  await started.promise;
  assert.equal(documents.openingStateV1.active(), true);
  assert.equal(documents.documentSwitchesV1.current(), switching);
  if (state === "cancelled") {
    const cancelled = new DOMException("Cancelled", "AbortError");
    completed.reject(cancelled);
    await assert.rejects(transaction, (error) => error === cancelled);
  } else {
    completed.resolve(state);
    assert.equal(await transaction, state);
  }
  assert.equal(documents.openingStateV1.active(), false, state);
  assert.equal(documents.documentSwitchesV1.current(), switching);
  switching.end();
  assert.equal(documents.documentSwitchesV1.current(), null);
}
console.log("An unstored example stays covered through its load and releases only its own opening state on settlement");
