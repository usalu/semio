/** 🧪️ Keeps a follower edit if a writer stored an archive while that edit still awaited guest application. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { encodeBackboneMessage } from "@semio-tech/framework/backbone";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import fixture from "./peer-stale-archive.fixture.json";

test("a writer's unrelated durable archive cannot settle an edit its guest has yet to apply", async () => {
  const root = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker");
  const { newArtifactState } = await import(join(root, "♻️artifact-lifecycle/🟦️.ts"));
  const { listenToPeers } = await import(join(root, "🚪️artifact-open/🟦️.ts"));
  const { artifacts, setWorkerPostTestSink } = await import(join(root, "🧾️document-state/🟦️.ts"));
  const { captureFolderCoverage, persistFolderArchive, takeFolderCoverage } = await import(join(root, "📁️folder/✍️write/🟦️.ts"));
  const { publishTrackedArchiveV1, receiveArchiveApplicationV1 } = await import(join(root, "📁️folder/📬️archive-receipt/🟦️.ts"));
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/fixture/follower-archive" } as const;
  const config = { documentId: fixture.document, actor: "actor", schema: fixture.schema, bindings: [binding] };
  const writerNotices: unknown[] = [], writerEvents: string[] = [];
  const writerChannel = { onmessage: null as null | ((event: MessageEvent) => Promise<void>), postMessage: (message: unknown) => writerNotices.push(message) };
  const followerChannel = { onmessage: null as null | ((event: MessageEvent) => Promise<void>), postMessage: () => {} };
  const writer = newArtifactState(config, fixture.document, writerChannel, "writer");
  const follower = newArtifactState(config, fixture.document, followerChannel, "follower");
  follower.follows = () => true;
  follower.pendingMutations.push({ id: fixture.followerEdit });
  const edit = { mutation_id: fixture.followerEdit, document_id: fixture.document, actor: "follower", dependencies: [], observed: null, target: [],
    diff: { schema: fixture.schema, payload: Uint8Array.of(4, 5) }, inverse: { schema: fixture.schema, payload: Uint8Array.of(9) },
    timestamp: { actor: 7n, physical_ms: 9n, logical: 1n }, transaction: null, verb: null, line: null };
  const frame = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([edit]) });
  const archiveOf = (edits: readonly string[]) => encodeDocumentArchiveBytes({
    parent_pack: new TextEncoder().encode(JSON.stringify(edits)), parent_spr: new Uint8Array(), members: [],
  });
  const archive = archiveOf(fixture.archiveEdits);
  using persisted = new Database(":memory:");
  persisted.exec("CREATE TABLE edits(id TEXT PRIMARY KEY)");
  const originalFetch = globalThis.fetch;
  globalThis.fetch = (async (_input: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    const exact = decodeDocumentArchiveBytes(new Uint8Array(init.body as ArrayBuffer));
    const names = new TextDecoder().decode(Uint8Array.from(exact.parent_pack));
    persisted.exec("DELETE FROM edits");
    persisted.query("INSERT INTO edits SELECT value FROM json_each(?)").run(names);
    return new Response(null, { status: 200 });
  }) as typeof fetch;
  artifacts.set(fixture.document, writer);
  let proofReceipt: number | undefined;
  setWorkerPostTestSink((value: { kind: string; archiveReceiptId?: number; archiveNeedsEditProof?: true; event?: { kind: string } }) => {
    if (value.kind === "event" && value.event) writerEvents.push(value.event.kind);
    if (value.event?.kind === "documentArchiveReplaced" && value.archiveNeedsEditProof) proofReceipt = value.archiveReceiptId;
  });
  try {
    listenToPeers(writer);
    listenToPeers(follower);
    await writerChannel.onmessage!({ data: { kind: "documentBackbone", message: frame } } as MessageEvent);
    expect(writerEvents).toContain("documentBackbone");
    captureFolderCoverage(writer);
    await persistFolderArchive(writer, binding, archive, takeFolderCoverage(writer));
    expect(writerEvents).toContain("documentArchiveHeld");
    const oracle = persisted.query("SELECT value AS id FROM json_each(?) WHERE value NOT IN (SELECT id FROM edits)")
      .all(JSON.stringify([fixture.followerEdit])) as { id: string }[];
    expect(oracle.map(row => row.id)).toEqual(fixture.expectedPending);
    expect(writerNotices).toEqual([]);
    await followerChannel.onmessage!({ data: { kind: "stored", ids: [fixture.followerEdit] } } as MessageEvent);
    expect(follower.pendingMutations.map((row: { id: string }) => row.id)).toEqual(fixture.expectedPending);
    const settled = archiveOf(fixture.finalArchiveEdits);
    await fetch("/fixture/follower-archive", { method: "PUT", body: settled.slice().buffer });
    const finalRows = persisted.query("SELECT id FROM edits ORDER BY rowid").all() as { id: string }[];
    expect(finalRows.map(row => row.id)).toEqual(fixture.finalArchiveEdits);
    artifacts.set(fixture.document, follower);
    publishTrackedArchiveV1(follower, settled);
    expect(proofReceipt).toBeDefined();
    expect(receiveArchiveApplicationV1(follower, { clientInstanceId: "follower", receiptId: proofReceipt!, status: "applied", coveredLocalEditIds: [fixture.followerEdit] })).toBe(true);
    expect(follower.pendingMutations).toHaveLength(0);
  } finally {
    globalThis.fetch = originalFetch;
    writer.docAbort.abort();
    follower.docAbort.abort();
    artifacts.delete(fixture.document);
    setWorkerPostTestSink(null);
  }
});

test.each(fixture.takeoverTiming)("writer takeover respects the captured base when read-back is %s submission", async (timing) => {
  const root = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker");
  const { newArtifactState } = await import(join(root, "♻️artifact-lifecycle/🟦️.ts"));
  const { artifacts, setWorkerPostTestSink } = await import(join(root, "🧾️document-state/🟦️.ts"));
  const { pollFolderOnce } = await import(join(root, "📁️folder/🟦️.ts"));
  const { captureFolderCoverage, persistFolderArchive, settleFolderArchive, takeFolderCoverage } = await import(join(root, "📁️folder/✍️write/🟦️.ts"));
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/fixture/follower-takeover" } as const;
  const config = { documentId: fixture.document, actor: "actor", schema: fixture.schema, bindings: [binding] };
  const state = newArtifactState(config, fixture.document, { postMessage() {} }, "follower");
  let follows = true;
  state.follows = () => follows;
  const archive = (ids: readonly string[]) => encodeDocumentArchiveBytes({
    parent_pack: new TextEncoder().encode(JSON.stringify(ids)), parent_spr: new Uint8Array(), members: [],
  });
  const held = archive(fixture.takeoverHeld);
  const oldSnapshot = archive(fixture.takeoverQueued);
  let current = timing === "unchanged" ? held : archive(fixture.takeoverNewer);
  state.folderArchive = held;
  state.folderBootstrapped = true;
  state.pendingMutations.push({ id: fixture.followerEdit });
  const originalFetch = globalThis.fetch;
  globalThis.fetch = (async (_input: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(current.slice(), { status: 200 });
    current = new Uint8Array(init.body as ArrayBuffer);
    return new Response(null, { status: 200 });
  }) as typeof fetch;
  artifacts.set(fixture.document, state);
  setWorkerPostTestSink(() => {});
  try {
    captureFolderCoverage(state);
    if (timing === "before") await pollFolderOnce(state, binding);
    await persistFolderArchive(state, binding, oldSnapshot, takeFolderCoverage(state));
    if (timing === "after") await pollFolderOnce(state, binding);
    follows = false;
    await pollFolderOnce(state, binding);
    await settleFolderArchive(state, 60);
    using persisted = new Database(":memory:");
    const saved = () => {
      const actual = new TextDecoder().decode(Uint8Array.from(decodeDocumentArchiveBytes(current).parent_pack));
      const rows = persisted.query("SELECT value AS id FROM json_each(?) ORDER BY key").all(actual) as { id: string }[];
      return rows.map(row => row.id);
    };
    if (timing === "unchanged") {
      expect(saved()).toEqual(fixture.takeoverQueued);
      expect(state.pendingMutations).toHaveLength(0);
      return;
    }
    expect(saved()).toEqual(fixture.takeoverNewer);
    expect(state.pendingMutations.map((row: { id: string }) => row.id)).toEqual(fixture.expectedPending);

    captureFolderCoverage(state);
    await persistFolderArchive(state, binding, archive(fixture.takeoverMerged), takeFolderCoverage(state));
    expect(saved()).toEqual(fixture.takeoverMerged);
    expect(state.pendingMutations).toHaveLength(0);
  } finally {
    globalThis.fetch = originalFetch;
    state.docAbort.abort();
    artifacts.delete(fixture.document);
    setWorkerPostTestSink(null);
  }
});
