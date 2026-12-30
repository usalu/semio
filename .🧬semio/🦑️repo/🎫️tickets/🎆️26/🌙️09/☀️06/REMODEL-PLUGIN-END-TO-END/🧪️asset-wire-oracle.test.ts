/** 🧪 Neutral CreateAsset vectors checked by AJV, SQLite and the TypeScript Pack implementation. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { encodePackValue, packUInt } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
const root = resolve(import.meta.dir, "../../../../../../.."), base = resolve(root, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any");
const dir = resolve(base, "🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit");
const json = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const fixture = json(resolve(dir, "🧫️asset-wire.json")), contract = json(resolve(dir, "🧬️asset-wire.json")), mutationSchema = json(resolve(base, "🧬️schema/🧬️mutations/🧷create-asset/🧬️schema/🔣️.json"));
test("CreateAsset wire vectors satisfy the independent schemas and stable UTF-8 field order", () => {
  const ajv = new Ajv({ strict: false }); ajv.addFormat("uint32", { type: "number", validate: (n: number) => Number.isInteger(n) && n >= 0 && n <= 0xffffffff });
  expect(ajv.compile(contract)(fixture)).toBe(true);
  const validate = ajv.compile(mutationSchema), db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const raw = { mutation: "createAsset", key: row.key, asset: { mime: row.mime, data: row.data.repeat(row.repeat), width: row.width, height: row.height } };
      expect(validate(raw)).toBe(true);
      const order = (value: object) => { db.run("CREATE TEMP TABLE fields (name TEXT NOT NULL)"); const add = db.prepare("INSERT INTO fields VALUES (?)"); for (const key of Object.keys(value)) add.run(key); const names = db.query("SELECT name FROM fields ORDER BY name COLLATE BINARY").all().map(row => (row as {name:string}).name); db.run("DROP TABLE fields"); return names; };
      expect(order(raw)).toEqual(["asset", "key", "mutation"]);
      expect(order(raw.asset)).toEqual(["data", "height", "mime", "width"]);
      const value = { ...raw, asset: { ...raw.asset, width: packUInt(BigInt(row.width)), height: packUInt(BigInt(row.height)) } };
      const bytes = encodePackValue(value);
      expect(createHash("sha256").update(bytes).digest("hex")).toBe(row.wireSha256);
      if (row.wireHex) expect(Buffer.from(bytes).toString("hex")).toBe(row.wireHex);
    }
  } finally { db.close(); }
});
