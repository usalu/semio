import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import fields from "./fields.json" with { type: "json" };
import vectors from "./🔣️.json" with { type: "json" };
import vectorSchema from "./🔣️.schema.json" with { type: "json" };
import { renderUiContractSchemaV1, renderUiContractTypegenV1, validateUiContractSchemaV1, type UiContractSchemaTableV1 } from "../../../../🧬️schema/🟦️projection/🖨️render/🟦️.ts";

const mirror = new URL("../../../../../../🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts", import.meta.url);
const schemaTable = new URL("../../../../🧬️schema/🟦️projection/🧬️schema/🔣️.json", import.meta.url);
const schemaOfTable = new URL("../../../../🧬️schema/🟦️projection/🧬️schema/🔣️.schema.json", import.meta.url);

test("the vectors and the published table satisfy their JSON schemas under an independent validator", () => {
  const ajv = new Ajv();
  expect(ajv.validate(vectorSchema, vectors), ajv.errorsText()).toBe(true);
  expect(ajv.validate(JSON.parse(readFileSync(schemaOfTable, "utf8")), JSON.parse(readFileSync(schemaTable, "utf8"))), ajv.errorsText()).toBe(true);
});

test("the in-process rendering equals the published mirror byte for byte", () => {
  expect(renderUiContractTypegenV1()).toBe(readFileSync(mirror, "utf8"));
  expect(JSON.parse(readFileSync(schemaTable, "utf8")).types).toHaveLength(92);
});

test("validation refuses unversioned, duplicate and mismatched rows", () => {
  for (const row of vectors.validation) {
    const table = { version: 1, header: "", types: row.types } as UiContractSchemaTableV1;
    if (row.error === null) expect(() => validateUiContractSchemaV1(table), row.name).not.toThrow();
    else expect(() => validateUiContractSchemaV1(table), row.name).toThrow(row.error);
  }
});

test("rendering joins the header and rows exactly", () => {
  for (const row of vectors.rendering) {
    const types = row.types.map((typescript, index) => ({ name: String.fromCharCode(65 + index), version: 1, typescript }));
    expect(renderUiContractSchemaV1({ version: 1, header: row.header, types }), row.name).toBe(row.expected);
  }
});

for (const spec of fields) test(spec.name + " preserves the optional wire fields in its published declaration", () => {
  const table = JSON.parse(readFileSync(schemaTable, "utf8")) as UiContractSchemaTableV1;
  const row = table.types.find(entry => entry.name === spec.name)!;
  expect(row.version).toBe(spec.version);
  for (const field of spec.fields) expect(row.typescript).toContain(field);
  expect(readFileSync(mirror, "utf8")).toContain(row.typescript);
});
