/** 🧪️ A held event is not the settled status of its captured write. */
import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes, type ArtifactActorConfig } from "../../../../../🟦️.ts";
import { newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { captureFolderCoverage, persistFolderArchive, takeFolderCoverage, trackSealingEdit } from "../../📁️folder/✍️write/🟦️.ts";

test("the actual folder worker can report held before captured coverage settles", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/save-outcome-law" } as const;
  const channel = new BroadcastChannel(`save-outcome-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "document", schema: "test.document", actor: "actor", bindings: [folder], watchExternal: false } as unknown as ArtifactActorConfig, "save-outcome-law", channel, "client");
  const events: string[] = [];
  let observed!: () => void, settle!: (rows: never[]) => void;
  const held = new Promise<void>(resolve => { observed = resolve; });
  const sealing = new Promise<never[]>(resolve => { settle = resolve; });
  const previousFetch = globalThis.fetch;
  setWorkerPostTestSink(message => {
    if (message.kind !== "event") return;
    events.push(message.event.kind);
    if (message.event.kind === "documentArchiveHeld") observed();
  });
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? 200 : 204 })) as typeof fetch;
  try {
    trackSealingEdit(state, sealing);
    captureFolderCoverage(state);
    const coverage = takeFolderCoverage(state);
    const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
    const writing = persistFolderArchive(state, folder, archive, coverage);
    await Promise.race([held, new Promise<never>((_, reject) => setTimeout(() => reject(new Error("no held event")), 3000))]);
    expect(events).toEqual(["documentArchiveHeld"]);
    settle([]);
    await writing;
    expect(events).toEqual(["documentArchiveHeld", "status"]);
  } finally {
    settle([]);
    state.closed = true;
    channel.close();
    globalThis.fetch = previousFetch;
    setWorkerPostTestSink(null);
  }
});
