import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./variant-fields.json";
import schema from "../🔣️.json";
import { parseCatalogueValue, parseGeometryNode } from "../🟦️.ts";

const readers: Record<string, (value: unknown) => unknown> = { CatalogueValue: (value) => parseCatalogueValue(value), GeometryNode: (value) => parseGeometryNode(value) };

for (const entry of cases) {
  test(`variant fields: ${entry.id}`, () => {
    const ajv = new Ajv({ strict: false, validateFormats: false });
    ajv.addSchema(schema);
    expect(ajv.validate({ $ref: `${schema.$id}#/$defs/${entry.type}` }, entry.value)).toBe(entry.valid);
    if (entry.valid) expect(readers[entry.type]!(entry.value)).toEqual(entry.value);
    else expect(() => readers[entry.type]!(entry.value)).toThrow();
  });
}
