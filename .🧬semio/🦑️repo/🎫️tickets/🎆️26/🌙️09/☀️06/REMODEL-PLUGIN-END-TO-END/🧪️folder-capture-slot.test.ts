import { expect, test } from "bun:test";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { captureFolderCoverage, takeFolderCoverage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";

test("an independent archive submit consumes the automatic capture slot", () => {
  const channel = new BroadcastChannel(`capture-slot-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [], watchExternal: false } as never, "capture-slot", channel, "client");
  const row = { id: "after-manual-read" } as never;
  try {
    state.pendingMutations.push(row);
    captureFolderCoverage(state);
    expect(takeFolderCoverage(state)).toEqual([row]);
    state.pendingMutations = [];
    expect(takeFolderCoverage(state)).toEqual([]);
  } finally { state.closed = true; channel.close(); }
});
