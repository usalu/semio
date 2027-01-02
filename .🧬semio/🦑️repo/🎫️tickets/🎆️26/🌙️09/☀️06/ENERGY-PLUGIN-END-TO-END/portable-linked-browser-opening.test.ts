import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import laws from "./portable-linked-browser-opening.json";
import { openBrowserDocumentV1, type BrowserDocumentOpeningPortV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";

test.each(laws)("$case observes only the original stored document", async ({ identity, stored, recovered, expected, refused }) => {
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE events(seq INTEGER PRIMARY KEY, step TEXT)");
    const stage = (step: string) => { oracle.run("INSERT INTO events(step) VALUES (?)", [step]); };
    const archive = Uint8Array.of(32, 63, 91);
    const port: BrowserDocumentOpeningPortV1 = {
      store: { read: async () => { stage("read"); return stored ? { bytes: archive, revision: 23, savedAt: 123, recovered } : null; } },
      writeInitial: async () => { stage("write"); return { ok: true, revision: 1 }; },
      start: async () => {
        stage("start");
        return {
          load: async (bytes, _signal, revision) => { expect(bytes).toBe(archive); expect(revision).toBe(23); stage("load"); },
          archive: async () => { stage("birth"); return archive; },
          identity: async () => { stage("identity"); return identity; },
          attach: async () => { stage("attach"); return true; },
          publish: async () => { stage("publish"); return true; },
          discard: async () => { stage("discard"); },
        };
      },
    };
    const opening = openBrowserDocumentV1(port, { id: "weather-stored-key", name: "Denver", schema: "stdio.epw" }, new AbortController().signal, { expectedDocumentId: "station-41" });
    if (refused) await expect(opening).rejects.toThrow(refused);
    else await expect(opening).resolves.toBeUndefined();
    expect(oracle.query<{step:string}, []>("SELECT step FROM events ORDER BY seq").all().map(row => row.step)).toEqual(expected);
  } finally { oracle.close(); }
});
