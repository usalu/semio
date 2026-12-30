import { afterEach, expect, mock, test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import fixture from "./browser-worker-custody.json";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

const storeRoot = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/", import.meta.url);
const mode = { value: "allow" };
const events: string[] = [];
const authority = Object.freeze({ generation: fixture.generation, permit: Object.freeze({}) });
let locked = false;
let cancelArchive = () => {};
mock.module(fileURLToPath(new URL("🌐️browser-store/🛤️archive-lane/🟦️.ts", storeRoot)), () => ({
  ARCHIVE_REFUSAL_HEADER_V1: "x-semio-refusal",
  browserArchiveLaneV1: () => ({
    async withWriterCustody(id: string, epoch: number, run: (scope: { custody: typeof authority; holder: string }) => Promise<unknown>) {
      expect(id).toBe(fixture.document);
      expect(epoch).toBe(fixture.epoch);
      events.push("lock");
      locked = true;
      try {
        if (mode.value === "stale") {
          events.push("refuse");
          throw Error("stale writer");
        }
        events.push("authorize");
        if (mode.value === "aborted") cancelArchive();
        return await run({ custody: authority, holder: "test-holder" });
      } finally {
        events.push("unlock");
        locked = false;
      }
    },
    announce(id: string, hashes: readonly string[]) {
      expect(locked).toBe(true);
      expect(id).toBe(fixture.document);
      expect(hashes).toEqual([fixture.reference]);
      events.push("announce");
    },
    async request(id: string, init: { custody: typeof authority; references: readonly string[]; epoch: number }) {
      expect(locked).toBe(true);
      expect(id).toBe(fixture.document);
      expect(init.custody).toBe(authority);
      expect(init.references).toEqual([fixture.reference]);
      expect(init.epoch).toBe(fixture.epoch);
      events.push("write");
      return { ok: true, text: async () => { events.push("response"); return ""; } };
    },
  }),
}));
mock.module(fileURLToPath(new URL("🌐️browser-store/🫧️images/🟦️.ts", storeRoot)), () => ({
  async keepBrowserImagesV1(_: unknown, id: string, _lines: unknown, _signal: unknown, announce: (hashes: readonly string[]) => void, _source: unknown, _missing: unknown, custody: typeof authority) {
    expect(locked).toBe(true);
    expect(id).toBe(fixture.document);
    expect(custody).toBe(authority);
    events.push("pin");
    if (mode.value === "pin-failure") throw Error("pin failure");
    const references = [fixture.reference];
    announce(references);
    return references;
  },
}));
const { writeFolder } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts");
afterEach(() => {
  setWorkerPostTestSink(null);
  events.length = 0;
  locked = false;
});

for (const scenario of fixture.cases) test(scenario.id, async () => {
  mode.value = scenario.mode;
  const independent = new Database(":memory:");
  try {
    const sequence = independent.query(`WITH stages(ordinal, name, visible) AS (
      VALUES
        (1, 'lock', 1), (2, 'authorize', ? <> 'stale'), (2, 'refuse', ? = 'stale'),
        (3, 'pin', ? NOT IN ('stale', 'aborted')), (4, 'announce', ? = 'allow'),
        (5, 'write', ? = 'allow'), (6, 'response', ? = 'allow'),
        (7, 'unlock', 1), (8, 'ack', ? = 'allow')
      ) SELECT name FROM stages WHERE visible ORDER BY ordinal`).all(...Array(7).fill(scenario.mode)) as { name: string }[];
    expect(sequence.map(row => row.name)).toEqual(scenario.events);
  } finally {
    independent.close();
  }
  setWorkerPostTestSink(() => events.push("ack"));
  const state = {
    canonicalFolderMirror: null,
    folderArchive: null,
    folderBootstrapped: false,
    docAbort: new AbortController(),
    config: { documentId: fixture.document, bindings: [], schema: "raster" },
    openClientInstanceId: "test-client",
  };
  cancelArchive = () => state.docAbort.abort(Error("archive cancelled"));
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const result = writeFolder(state as never, { kind: "browser", dataClass: "persistedLocalOnly", key: fixture.document, epoch: fixture.epoch }, archive);
  if (scenario.saved) await result;
  else await expect(result).rejects.toThrow(scenario.error);
  expect(events).toEqual(scenario.events);
  expect(state.folderArchive).toBe(scenario.saved ? archive : null);
});
