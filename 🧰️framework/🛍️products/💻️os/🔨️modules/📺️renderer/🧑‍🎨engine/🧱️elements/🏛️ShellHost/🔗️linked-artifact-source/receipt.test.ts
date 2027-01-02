import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import fixture from "./receipt.fixture.json";
import { hashArchivedArtifactV1, hashKeptArtifactV1, type LinkedArtifactPortV1, type LinkedProgramHandleV1 } from "./🟦️.ts";

const dialect = { artifactKind: "weather", standard: "test", subset: "epw" };
const appId = "weather@test/epw#editor";
function world(onDestroy?: () => void) {
  const snapshot = Uint8Array.from({ length: fixture.size }, (_, i) => i % 251);
  const archive = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [], members: [] } as never);
  const chunks: Uint8Array[] = [];
  let offset = 0, destroyed = false;
  const handle: LinkedProgramHandleV1 = {
    createApp: async () => 2,
    destroyApp: async () => { destroyed = true; onDestroy?.(); },
    loadAppDocumentArchive: async () => {},
    readAppDocumentIdentity: async () => ({ app_instance_id: 2, parent_document_id: "kept", base_revision: 3n }),
    submitMediaExport: async (_id, _port, documentId, revision) => ({ app_instance_id: 2, parent_document_id: documentId, operation_id: 1n, base_revision: revision, generation: 1n }),
    pollMediaExport: async (_id, operation) => ({ handle: operation, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: "application/vnd.semio.pack", total_bytes: BigInt(snapshot.length), detail: "", descriptor: [] }),
    takeMediaExportChunk: async (_id, operation) => { const data = snapshot.slice(offset, offset + 4096); offset += data.length; chunks.push(data); return { handle: operation, data, terminal: offset === snapshot.length }; },
    cancelMediaExport: async () => {},
  };
  const port: LinkedArtifactPortV1 = {
    openPrograms: () => { throw Error("must not consult open programs"); },
    plugin: () => ({ handle, apps: [{ id: appId, dialect, io: { artifactSchema: "test" } }] as never }),
    loadPlugin: async () => {},
    keptDocument: () => ({ schema: "test", surface: { pluginId: "test", appId } } as never),
    readKept: async () => archive,
    drain: async () => {},
    blob: async () => undefined,
  };
  return { port, snapshot, archive, chunks, isDestroyed: () => destroyed };
}

test("hashes the exact reopened kept snapshot, never the open program", async () => {
  const w = world();
  const result = await hashKeptArtifactV1(w.port, "kept", dialect, new AbortController().signal, 3n);
  expect(result).toEqual({ hash: Buffer.from(blake3(w.snapshot)).toString("hex"), size: fixture.size });
  expect(w.isDestroyed()).toBe(true);
  expect(w.chunks.every(c => c.every(b => b === 0))).toBe(true);
  expect(w.archive.every(b => b === 0)).toBe(true);
});

test("revision mismatch and cancellation retire owned data", async () => {
  const mismatch = world();
  await expect(hashKeptArtifactV1(mismatch.port, "kept", dialect, new AbortController().signal, 4n)).rejects.toThrow("link-read.stale-target");
  expect(mismatch.isDestroyed()).toBe(true);
  expect(mismatch.archive.every(b => b === 0)).toBe(true);
  const controller = new AbortController();
  const cancelled = world(() => setTimeout(() => controller.abort(), 0));
  await expect(hashKeptArtifactV1(cancelled.port, "kept", dialect, controller.signal, 3n)).rejects.toThrow();
  expect(cancelled.isDestroyed()).toBe(true);
  expect(cancelled.chunks.every(c => c.every(b => b === 0))).toBe(true);
  expect(cancelled.archive.every(b => b === 0)).toBe(true);
});

test("borrowed archive stays intact and produces the same receipt", async () => {
  const w = world();
  const original = w.archive.slice();
  const handle = w.port.plugin("test")!.handle;
  const receipt = await hashArchivedArtifactV1({ handle, appId, drain: async () => {} }, "kept", w.archive, new AbortController().signal, 3n);
  expect(receipt).toEqual({ hash: Buffer.from(blake3(w.snapshot)).toString("hex"), size: fixture.size });
  expect(w.archive).toEqual(original);
  expect(w.isDestroyed()).toBe(true);
});
