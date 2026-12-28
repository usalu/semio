/** 📸️ A capture keeps its pictures inside the document, so what the browser folder saves must read back byte for byte; SQLite states the sizes independently. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { encodeSavableArchiveV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { browserFolderV1, BROWSER_DATA_DIR, type BrowserDocumentHeadV1, type BrowserDocumentRecordsV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import corpus from "./🧫️cases.json";

const url = `/semio-backbone?uri=${encodeURIComponent(`folder://${BROWSER_DATA_DIR}/os/autosave/capture`)}&documentId=one`;
const picture = (bytes: number, seed: number): number[] => Array.from({ length: bytes }, (_, index) => (index * 31 + seed) & 255);

function stored() {
  const heads = new Map<string, BrowserDocumentHeadV1>(), archives = new Map<string, Uint8Array>();
  const records: BrowserDocumentRecordsV1 = {
    head: async (key) => heads.get(key),
    heads: async () => [...heads.values()],
    archive: async (key) => archives.get(key),
    commit: async (head, archive) => void (heads.set(head.key, head), archives.set(head.key, archive)),
    remove: async (event) => void (heads.delete(event.key), archives.delete(event.key)),
    removeIfUnchanged: async () => false,
    append: async () => {},
    events: async () => [],
  };
  return () => browserFolderV1({ records, locks: undefined, channel: { post: () => {}, listen: () => () => {} }, now: () => 1 });
}

describe("a saved capture", () => {
  for (const row of corpus.cases)
    test(row.name, async () => {
      const page = stored(), before = new Uint8Array([1, 2, 3]);
      await page().request(url, { method: "PUT", body: before.slice().buffer }, "first");
      const pictures = row.photos.flatMap(picture);
      const archive = { parent_pack: pictures, parent_spr: [7], members: [] };
      const bytes = encodeSavableArchiveV1(archive, corpus.maximumBytes);
      const database = new Database(":memory:");
      const { fits } = database.query("select sum(value) + 1 < ?2 as fits from json_each(?1)").get(JSON.stringify(row.photos), corpus.maximumBytes) as { fits: number };
      expect([bytes !== null, fits === 1]).toEqual([row.kept, row.kept]);
      if (bytes !== null) await page().request(url, { method: "PUT", body: bytes.slice().buffer }, "first");
      const read = new Uint8Array(await (await page().request(url, undefined, "second")).arrayBuffer());
      if (row.kept) expect(Buffer.from(decodeDocumentArchiveBytes(read).parent_pack).equals(Buffer.from(pictures))).toBe(true);
      else expect([...read]).toEqual([...before]);
    });
});
