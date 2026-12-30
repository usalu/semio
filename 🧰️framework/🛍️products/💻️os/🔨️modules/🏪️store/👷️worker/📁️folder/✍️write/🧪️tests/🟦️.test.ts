import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { newArtifactState } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink, type ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import { acknowledgeStoredFolderMutationsV1, discardUnsavedEdits, persistFolderArchive, settleFolderArchive } from "../🟦️.ts";
import { parseArtifactEvent, wireArtifactEvent } from "../../../../../../../../🔨️modules/🛰️backbone/🎭️artifact-actor/🟦️.ts";
import { GuestUnwrittenEditsV1 } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts";
import stored from "./stored-edits.json" with { type: "json" };
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$key keeps locally admitted edits when the browser attachment follows another tab", async ({ key, schema, failure, pending }) => {
  const binding = { kind: "browser", dataClass: "persistedLocalOnly", key } as const;
  const config = { documentId: key, actor: "actor", schema, bindings: [binding] } as ArtifactState["config"];
  const channel = new BroadcastChannel(`test-${crypto.randomUUID()}`);
  const state = newArtifactState(config, key, channel, crypto.randomUUID());
  const seen: (string | undefined)[] = [];
  setWorkerPostTestSink(message => {
    if (message.kind === "event" && message.event.kind === "status") seen.push(message.event.writeFailure?.code);
  });
  const held = encodeDocumentArchiveBytes({ parent_spr: new Uint8Array(), parent_pack: new Uint8Array([1]), members: [] });
  const draft = encodeDocumentArchiveBytes({ parent_spr: new Uint8Array(), parent_pack: new Uint8Array([2]), members: [] });
  state.folderArchive = held;
  const edit = { id: "edit" } as ArtifactState["pendingMutations"][number];
  state.pendingMutations.push(edit);
  state.status = { ...state.status, pendingMutations: pending };
  try {
    await persistFolderArchive(state, binding, draft, []);
    expect(seen).toEqual([failure]);
    expect(state.status.persisted).toBe(false);
    expect(state.pendingMutations).toEqual([edit]);
    expect(state.folderArchive).toBe(held);
    expect(await settleFolderArchive(state, 0)).toBe(false);
  } finally {
    discardUnsavedEdits(state);
    state.docAbort.abort();
    channel.close();
    setWorkerPostTestSink(null);
  }
});

test.each(stored)("$name", ({ sent, covered, kept }) => {
  const key = `stored-${crypto.randomUUID()}`;
  const config = { documentId: key, actor: "actor", schema: "test", bindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key }] } as unknown as ArtifactState["config"];
  const channel = new BroadcastChannel(key);
  const state = newArtifactState(config, key, channel, crypto.randomUUID());
  const unwritten = new GuestUnwrittenEditsV1();
  for (const id of sent) unwritten.sent(new TextEncoder().encode(id), [id]);
  state.pendingMutations.push(...sent.map((id) => ({ id }) as ArtifactState["pendingMutations"][number]));
  setWorkerPostTestSink((message) => {
    if (message.kind !== "event") return;
    const event = parseArtifactEvent(wireArtifactEvent(message.event) as Record<string, unknown>);
    if (event.kind === "documentEditsStored") unwritten.written(event.ids);
  });
  try {
    acknowledgeStoredFolderMutationsV1(state, state.pendingMutations.filter((envelope) => covered.includes(envelope.id)));
    expect(unwritten.messages().map((message) => new TextDecoder().decode(message))).toEqual(kept);
    expect(state.pendingMutations.map((envelope) => envelope.id)).toEqual(kept);
  } finally {
    state.docAbort.abort();
    channel.close();
    setWorkerPostTestSink(null);
  }
});
