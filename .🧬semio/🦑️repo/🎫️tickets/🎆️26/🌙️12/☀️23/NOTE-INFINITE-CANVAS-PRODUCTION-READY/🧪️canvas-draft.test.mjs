import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { canonical, key, read, write, outcome, retireExact } from "./🟨️canvas-draft-owner.mjs";
const load = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const fixture = load("./🔣️canvas-draft.json");
const validate = new Ajv({ strict: false }).compile(load("./🧬️canvas-draft.schema.json"));
test("owner-bound candidates round trip and reconcile independently", async () => {
  const data = new Map(); const storage = { getItem: k => data.get(k) ?? null, setItem: (k,v) => data.set(k,v), removeItem: k => data.delete(k) };
  const db = new Database(":memory:");
  try {
    for (const record of fixture.records) {
      expect(validate(record)).toBe(true); expect(write(storage, record, validate)).toBe(true);
      expect(read(storage, record, validate)).toEqual(record);
      expect(JSON.parse(db.query("select json(?1) as value").get(canonical(record.draft)).value)).toEqual(record.draft);
      for (const row of fixture.cases) {
        const address = { ...record }; if (row.change === "document") address.hostDocument += "-foreign"; if (row.change === "plugin") address.plugin += "-foreign"; if (row.change === "app") address.app += "-foreign"; if (row.change === "canvas") address.canvas += "-foreign"; if (row.change === "block") address.block += "-foreign";
        const published = row.published === "base" ? record.base : row.published === "draft" ? record.draft : { ...record.base, kind: record.base.kind, ...(record.base.kind === "text" ? { paragraphs: [] } : { tex: "other" }) };
        const oracle = db.query("select case when ?1 != ?2 or ?3 != ?4 or ?5 != ?6 or ?16 != ?17 or ?18 != ?19 then ?7 when ?8 then ?9 when ?10 = ?11 then ?12 when ?13 = ?11 then ?14 else ?15 end as v").get(record.hostDocument,address.hostDocument,record.canvas,address.canvas,record.block,address.block,"foreign",row.live?1:0,"blocked",canonical(record.draft),canonical(published),"settled",canonical(record.base),"offer","conflict",record.plugin,address.plugin,record.app,address.app);
        expect(outcome(record,address,published,row.live)).toBe(row.expected); expect(oracle.v).toBe(row.expected);
      }
      expect(await retireExact(storage, async (_owner, cb) => cb(false), record, () => record.draft, validate, { owner: record.owner, revision: record.revision })).toBe(false);
      const newer = { ...record, revision: "rev-2" }; expect(write(storage,newer,validate)).toBe(true);
      expect(await retireExact(storage, async (_owner, cb) => cb(true), record, () => record.draft, validate, { owner: record.owner, revision: record.revision })).toBe(false);
      expect(read(storage,newer,validate)).toEqual(newer);
      expect(await retireExact(storage, async (_owner, cb) => cb(true), newer, () => newer.draft, validate, { owner: newer.owner, revision: record.revision })).toBe(false);
      expect(await retireExact(storage, async (_owner, cb) => cb(true), newer, () => newer.base, validate, { owner: newer.owner, revision: newer.revision })).toBe(false);
      expect(await retireExact(storage, async (_owner, cb) => cb(true), newer, () => newer.draft, validate, { owner: newer.owner, revision: newer.revision })).toBe(true);
    }
    expect(write({ setItem() { throw Error("quota"); } },fixture.records[0],validate)).toBe(false);
    expect(key(fixture.records[0])).not.toBe(key({ ...fixture.records[0], hostDocument: "other" }));
  } finally { db.close(); }
});
