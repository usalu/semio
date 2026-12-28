/** 🗄️ A stored document no program reads is kept aside byte for byte and is never lost at any step: the real folder port over a folder that answers like the browser data of a static site, decided again by SQLite. @see ../🟦️.ts */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import { readBackbonePayload, writeBackbonePayload } from "../../../../../../../🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/🟦️.ts";
import { UnloadedDocumentsV1 } from "../../🟦️.ts";
import { BROWSER_DATA_DIR, browserDocumentKeyV1, browserFolderV1, type BrowserDocumentHeadV1, type BrowserDocumentLocksV1, type BrowserDocumentRecordsV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { browserStoredDocumentsV1, folderStoredDocumentsV1, keepUnloadedDocumentV1, replaceStoredDocumentV1 } from "../🟦️.ts";
import { isKeptDocumentIdV1 } from "../🏷️name/🟦️.ts";
import { archiveOf, contentOf, FakeFolder, type Folder } from "./🫙️folder/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json";

const at = new Date(corpus.day);

/** 🧮️ The same rule decided by SQLite: a kept name is taken by a primary key, never replaced. */
function model(folder: Folder, present: readonly string[]): Folder {
  const db = new Database(":memory:");
  db.run("CREATE TABLE entry (id TEXT PRIMARY KEY, content TEXT NOT NULL)");
  const insert = db.prepare("INSERT OR IGNORE INTO entry VALUES (?1, ?2)");
  for (const [id, content] of Object.entries(folder)) insert.run(id, content);
  const read = (id: string): string | null => (db.query("SELECT content FROM entry WHERE id = ?1").get(id) as { content: string } | null)?.content ?? null;
  for (const id of new Set([Object.keys(folder)[0]!, present[0]!])) {
    const content = read(id);
    for (let ordinal = 1; content !== null; ordinal += 1) {
      const name = `${id}.kept-${corpus.day.slice(0, 10)}${ordinal > 1 ? `-${ordinal}` : ""}`;
      insert.run(name, content);
      if (read(name) === content) break;
    }
  }
  db.run("INSERT INTO entry VALUES (?1, ?2) ON CONFLICT (id) DO UPDATE SET content = excluded.content", [present[0]!, present[1]!]);
  return Object.fromEntries((db.query("SELECT id, content FROM entry").all() as { id: string; content: string }[]).map((row) => [row.id, row.content]));
}

test("the corpus is valid", () => expect(new Ajv2020().validate(corpus.schema, corpus)).toBe(true));

describe("keeping a stored entry aside", () => {
  for (const row of corpus.replacements)
    test(row.id, async () => {
      const folder = new FakeFolder(row.folder as unknown as Folder);
      const stored = folderStoredDocumentsV1("/data", folder.request);
      const result = await replaceStoredDocumentV1(stored, { documentId: Object.keys(row.folder)[0]!, present: async () => ({ documentId: row.present[0]!, bytes: archiveOf(row.present[1]!) }), at });
      expect(result).toEqual({ keptId: row.kept, documentId: row.present[0]! });
      expect(folder.contents()).toEqual(row.after as unknown as Folder);
      expect(model(row.folder as unknown as Folder, row.present)).toEqual(row.after as unknown as Folder);
    });
});

describe("a move that fails changes no stored entry and says so", () => {
  for (const row of corpus.failures)
    test(row.id, async () => {
      const folder = new FakeFolder(row.folder as unknown as Folder);
      const before = folder.entries.get("house")!.bytes.slice();
      folder.fault = row.fault;
      const documents = new UnloadedDocumentsV1();
      documents.mark({ documentId: "house", folders: ["/data"], name: "House", cancelled: false, keep: () => {} });
      let attached = 0;
      await keepUnloadedDocumentV1(documents, { documentId: "house", folders: ["/data"] }, {
        stored: folderStoredDocumentsV1("/data", folder.request),
        present: async () => {
          if (row.fault === "no-present") throw new Error("the program is gone");
          if (row.fault === "other-writer") folder.other("house", "old:other");
          return { documentId: row.present[0]!, bytes: archiveOf(row.present[1]!) };
        },
        attach: async () => ((attached += 1), true),
        download: () => {},
        now: () => at,
      });
      folder.fault = null;
      const expected = row.fault === "other-writer" ? archiveOf("old:other") : before;
      expect([...folder.entries.get("house")!.bytes]).toEqual([...expected]);
      expect(folder.writes.filter((id) => !isKeptDocumentIdV1(id))).toEqual([]);
      if (row.fault === "other-writer") expect(contentOf(folder.entries.get("house.kept-2026-12-24")!.bytes)).toBe("old:A");
      expect(attached).toBe(0);
      expect(documents.rows()[0]).toMatchObject({ keepFailed: true, keeping: false });
      expect(documents.rows()[0]!.kept).toBeUndefined();
      expect(documents.holds("/data", "house")).toBe(true);
    });
});

test("the desktop folder keeps and reads back bytes no program reads, under a kept name only", async () => {
  const folder = mkdtempSync(join(tmpdir(), "semio-kept-"));
  const bytes = new Uint8Array([1, 2, 3]);
  try {
    await writeBackbonePayload(`folder://${folder}`, "house.kept-2026-12-24", null, bytes);
    expect([...(await readBackbonePayload(`folder://${folder}`, "house.kept-2026-12-24"))!]).toEqual([...bytes]);
    await expect(writeBackbonePayload(`folder://${folder}`, "house", null, bytes)).rejects.toThrow();
    expect(await readBackbonePayload(`folder://${folder}`, "house")).toBeNull();
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

/** 🌐️ One origin's browser storage and writer locks, as two contexts of it see them. */
function browserOrigin() {
  const heads = new Map<string, BrowserDocumentHeadV1>(), archives = new Map<string, Uint8Array>(), holders = new Set<string>();
  const records: BrowserDocumentRecordsV1 = {
    head: async (key) => heads.get(key),
    heads: async () => [...heads.values()],
    archive: async (key) => archives.get(key),
    commit: async (head, archive) => void (heads.set(head.key, head), archives.set(head.key, archive)),
    remove: async () => {},
    removeIfUnchanged: async () => false,
    append: async () => {},
    events: async () => [],
  };
  const locks = {
    request: (async (name: string, options: LockOptions, callback: (lock: Lock | null) => unknown) => {
      if (holders.has(name)) return options.ifAvailable ? callback(null) : new Promise((_, refuse) => options.signal?.addEventListener("abort", () => refuse(options.signal!.reason), { once: true }));
      holders.add(name);
      try {
        return await callback({ name, mode: "exclusive" });
      } finally {
        holders.delete(name);
      }
    }) as BrowserDocumentLocksV1["request"],
  };
  const context = () => browserFolderV1({ records, locks, channel: { post: () => {}, listen: () => () => {} }, now: () => at.getTime() });
  return { context };
}

describe("the browser data folder of a shell without a server", () => {
  const path = `${BROWSER_DATA_DIR}/os/autosave/bim`;
  const key = (id: string) => browserDocumentKeyV1(path, id);
  const settled = () => new Promise((resolve) => setTimeout(resolve, 0));
  const present = async () => ({ documentId: "house", bytes: archiveOf("new") });

  test("keeps the entry aside and hands the writing of both entries back", async () => {
    const origin = browserOrigin();
    const stored = browserStoredDocumentsV1(path, origin.context());
    await stored.write("house", archiveOf("old:A"));
    await replaceStoredDocumentV1(stored, { documentId: "house", present, at });
    expect(contentOf((await stored.read("house"))!)).toBe("new");
    expect(contentOf((await stored.read("house.kept-2026-12-24"))!)).toBe("old:A");
    await settled();
    const worker = origin.context();
    expect([await worker.claim(key("house"), "worker"), await worker.claim(key("house.kept-2026-12-24"), "worker")]).toEqual([true, true]);
  });

  test("changes nothing while another tab writes the document", async () => {
    const origin = browserOrigin();
    const stored = browserStoredDocumentsV1(path, origin.context());
    await stored.write("house", archiveOf("old:A"));
    await settled();
    expect(await origin.context().claim(key("house"), "other")).toBe(true);
    await expect(replaceStoredDocumentV1(stored, { documentId: "house", present, at })).rejects.toThrow("(423)");
    expect(contentOf((await stored.read("house"))!)).toBe("old:A");
  });
});
