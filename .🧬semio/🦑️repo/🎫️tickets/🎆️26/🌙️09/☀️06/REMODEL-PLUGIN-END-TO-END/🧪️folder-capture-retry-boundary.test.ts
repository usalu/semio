import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { captureFolderCoverage, folderWorkUnacknowledged, persistFolderArchive, takeFolderCoverage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

test("a failed drain returns while retry still owns the captured row", async () => {
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/coverage-retry" } as const;
  const channel = new BroadcastChannel(`capture-retry-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [binding], watchExternal: false } as never, "capture-retry", channel, "client");
  const row = { id: "row" } as never;
  const previousFetch = globalThis.fetch;
  let puts = 0, success!: () => void;
  const done = new Promise<void>(resolve => { success = resolve; });
  setWorkerPostTestSink(message => { if (message.kind === "event" && message.event.kind === "status" && puts >= 2 && message.event.writeFailure === undefined) success(); });
  globalThis.fetch = (async (_url: string, init?: RequestInit) => init?.method === "PUT" ? new Response(null, { status: ++puts === 1 ? 507 : 200 }) : new Response(null, { status: 204 })) as typeof fetch;
  try {
    state.pendingMutations.push(row);
    state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
    state.pendingDocumentBackboneBytes = 7;
    state.pendingDocumentBackboneMessages = 1;
    captureFolderCoverage(state);
    const first = takeFolderCoverage(state);
    const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
    await persistFolderArchive(state, binding, archive, first);
    expect(puts).toBe(1);
    expect(folderWorkUnacknowledged(state)).toBe(true);
    captureFolderCoverage(state);
    const second = takeFolderCoverage(state);
    expect(second).toEqual(first);
    await Promise.race([done, new Promise<never>((_, reject) => setTimeout(() => reject(new Error("retry did not settle")), 3000))]);
    expect(puts).toBe(2);
    expect(state.pendingMutations).toEqual([]);
    expect(second).toEqual([row]);
    expect(state.exactLocalEnvelopes.get(row)).toBeUndefined();
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.pendingDocumentBackboneMessages).toBe(0);
  } finally { state.closed = true; channel.close(); globalThis.fetch = previousFetch; setWorkerPostTestSink(null); }
});
