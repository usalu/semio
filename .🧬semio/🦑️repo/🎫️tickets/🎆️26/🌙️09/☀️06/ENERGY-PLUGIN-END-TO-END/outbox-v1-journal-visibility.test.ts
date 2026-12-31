import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { recoveryIndexedDbV1 } from "./recovery-idb-fixture.ts";
import fixture from "./outbox-v1-journal-visibility.fixture.json";

const schema = { type: "object", required: ["scope", "other", "journalKey", "journal", "drafts"], properties: {
  scope: { type: "object", required: ["user", "document"] }, other: { type: "object", required: ["user", "document"] },
  journalKey: { type: "string" }, journal: { type: "object", required: ["kind", "holder", "scope", "edit"] }, drafts: { type: "array", minItems: 3, maxItems: 3, items: { type: "string" }, uniqueItems: true },
}};
const result = <T>(r: IDBRequest<T>) => new Promise<T>((resolve, reject) => { r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); });
const done = (t: IDBTransaction) => new Promise<void>((resolve, reject) => { t.oncomplete = () => resolve(); t.onabort = () => reject(t.error); });
const edit = (id: string) => ({ id, dependencies: [], payload: { exact: id } });

test("v1 predecessor indexed operations do not see a string-key journal row", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const source = await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js", "utf8");
  expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
  const start = source.indexOf("const E6=\"semio-outbox\""), end = source.indexOf("let O6;const ap=", start);
  expect(start).toBeGreaterThanOrEqual(0); expect(end).toBeGreaterThan(start);
  const legacy = new Function(source.slice(start, end) + ";return R6;")();
  const { IDBFactory } = await recoveryIndexedDbV1(), factory = new IDBFactory(), box = legacy({factory});
  expect(await box.count(fixture.scope.user)).toBe(0);
  const db = await result(factory.open("semio-outbox", 1));
  const journal = { sequence: fixture.journalKey, ...fixture.journal };
  try {
    const write = db.transaction("entries", "readwrite"), committed = done(write);
    await result(write.objectStore("entries").add(journal)); await committed;
    const inspect = async () => { const tx = db.transaction("entries", "readonly"), complete = done(tx), store = tx.objectStore("entries");
      const [rows, entry, scope, user] = await Promise.all([result(store.getAll()), result(store.index("entry").getAll()), result(store.index("scope").getAll()), result(store.index("user").getAll())]); await complete; return {rows, entry, scope, user}; };
    expect(await inspect()).toEqual({rows:[journal], entry:[], scope:[], user:[]});
    const first = box.writer(fixture.scope), second = box.writer(fixture.scope), other = box.writer(fixture.other);
    try {
      first.append([edit(fixture.drafts[0]!) ]); second.append([edit(fixture.drafts[1]!) ]); other.append([edit(fixture.drafts[2]!) ]);
      await Promise.all([first.settled(), second.settled(), other.settled()]);
      let snapshot = await inspect();
      expect(snapshot.rows.find((row: any) => row.sequence === fixture.journalKey)).toEqual(journal);
      expect(snapshot.rows.filter((row: any) => typeof row.sequence === "number").map((row: any) => row.sequence).sort()).toEqual([1, 2, 3]);
      expect(snapshot.entry.length).toBe(3); expect(snapshot.scope.length).toBe(3); expect(snapshot.user.length).toBe(3);
      expect(await box.count(fixture.scope.user)).toBe(2); expect(await box.count(fixture.other.user)).toBe(1);
      const adopted = await second.adopt(); expect(adopted.map((row: any) => row.id)).toEqual([fixture.drafts[0]]);
      second.remove([fixture.drafts[0], fixture.journalKey]); await second.settled();
      snapshot = await inspect(); expect(snapshot.rows.find((row: any) => row.sequence === fixture.journalKey)).toEqual(journal);
      expect(await box.count(fixture.scope.user)).toBe(1);
      expect(await box.clear(fixture.scope.user)).toBe(1); expect(await box.clear(fixture.other.user)).toBe(1);
      expect(await inspect()).toEqual({rows:[journal], entry:[], scope:[], user:[]});
      expect(await box.clear(fixture.scope.user)).toBe(0);
    } finally { await Promise.all([first.close(), second.close(), other.close()]); }
  } finally { db.close(); }
});
