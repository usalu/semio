import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📄️natural-file/🦀️.rs";

test("natural IDF loss has one bilingual declared reason", async () => {
  const contract = await Bun.file(import.meta.dir + "/natural-idf-save-declared.json").json();
  const schema = await Bun.file(import.meta.dir + "/natural-idf-save-declared.schema.json").json();
  const validate = new Ajv().compile(schema);
  expect(validate(contract)).toBe(true);
  expect(validate({ ...contract, params: { detail: "x" } })).toBe(false);
  const db = new Database(":memory:");
  try {
    const row = db.query("select json_extract(?1, ?2) code, json_type(?1, ?3) params, json_extract(?1, ?4) en, json_extract(?1, ?5) de").get(JSON.stringify(contract), "$.code", "$.params", "$.en", "$.de");
    expect(row).toEqual({ code: contract.code, params: "object", en: contract.en, de: contract.de });
    expect(Object.keys(contract.params)).toHaveLength(0);
    expect(contract.en).not.toBe(contract.de);
    const source = await Bun.file(root).text();
    for (const value of [contract.code, contract.en, contract.de]) expect(source).toContain(JSON.stringify(value));
    expect(source).toContain("(NATURAL_IDF_LOSS_CODE, LocalizedLabel::native(");
  } finally { db.close(); }
});
