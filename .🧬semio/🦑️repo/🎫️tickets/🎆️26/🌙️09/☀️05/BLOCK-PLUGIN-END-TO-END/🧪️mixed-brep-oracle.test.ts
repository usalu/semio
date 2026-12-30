import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import { countBy, findIndex } from "lodash-es";
const file = "✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/📤️brep-source/🧭️target/🔣️scan.json";
const law = JSON.parse(readFileSync(file, "utf8")).mixedOriginals;

test("mixed source law counts representation identity and keeps distinct bytes", () => {
  const valid = new Ajv2020().compile({ type: "object", required: ["sourceId", "rows", "cases"], properties: { sourceId: { type: "string", minLength: 1 }, rows: { type: "array", minItems: 2, maxItems: 2, items: { type: "object", required: ["id", "storage", "pack"], properties: { id: { type: "string" }, storage: { enum: ["inline", "retained"] }, pack: { type: "array", minItems: 1, items: { type: "integer", minimum: 0, maximum: 255 } } } } }, cases: { type: "array", minItems: 3 } } });
  expect(valid(law)).toBe(true);
  expect(countBy(law.rows, "storage")).toEqual({ inline: 1, retained: 1 });
  expect(Buffer.from(law.rows[0].pack).equals(Buffer.from(law.rows[1].pack))).toBe(false);
  for (const row of law.cases) {
    const index = findIndex(law.rows, entry => entry.id === row.target);
    expect(row.expected).toBe(row.target === "unique" ? "choose" : `export:${index}`);
    expect(row.probes).toEqual(row.target === "unique" ? [2, 2] : [0, 0]);
  }
});
