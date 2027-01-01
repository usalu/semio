import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { hashArchivedArtifactV1, type LinkedProgramHandleV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

const revision = BigInt(fixture.revision);
const archive = { parent_pack: [7], parent_spr: [8], members: [] };

for (const row of fixture.cases) test(row.id, async () => {
  const events: string[] = [];
  const identity = { app_instance_id: 3, parent_document_id: fixture.artifact, base_revision: revision };
  const handle = { ...identity, operation_id: 2n, generation: 1n };
  const payload = new Uint8Array(row.size);
  for (let index = 0; index < payload.length; index++) payload[index] = (index * 17 + 97) % 256;
  const exportedPages: Uint8Array[] = [];
  let reads = 0;
  let offset = 0;
  const program: LinkedProgramHandleV1 = {
    createApp: async (id) => { expect(id).toBe(fixture.app); events.push("create"); return 3; },
    loadAppDocumentArchive: async (id, value) => { expect(id).toBe(3); expect(value).toBe(archive); events.push("load"); },
    readAppDocumentIdentity: async (id) => { expect(id).toBe(3); reads++; return reads === 2 && row.stale ? { ...identity, base_revision: revision + 1n } : identity; },
    submitMediaExport: async (id, port, document, submittedRevision) => {
      expect([id, port, document, submittedRevision]).toEqual([3, "semio.snapshot.pack", fixture.artifact, revision]);
      events.push("submit");
      return handle;
    },
    pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: "application/vnd.semio.pack", total_bytes: BigInt(payload.length), detail: "", descriptor: [] }),
    takeMediaExportChunk: async (id, demand) => {
      expect(id).toBe(3);
      expect(demand).toBe(handle);
      const data = payload.slice(offset, offset + fixture.page);
      offset += data.length;
      exportedPages.push(data);
      return { handle, data, terminal: offset === payload.length };
    },
    cancelMediaExport: async () => { events.push("cancel"); },
    destroyApp: async (id) => { expect(id).toBe(3); events.push("destroy"); },
  };
  const result = hashArchivedArtifactV1({ handle: program, appId: fixture.app, drain: async () => { events.push("drain"); } }, fixture.artifact, archive, new AbortController().signal, revision);
  if (row.stale) await expect(result).rejects.toThrow("link-read.stale-target");
  else expect(await result).toEqual({ hash: Buffer.from(blake3(payload)).toString("hex"), size: payload.length });
  expect(events).toEqual(fixture.lifecycle);
  expect(exportedPages.every(page => page.every(value => value === 0))).toBe(true);
});
