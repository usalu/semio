import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./cases.json";
import schema from "../../🧬️schema/📸️snapshot/🔣️.json";
import { parseGeometryNode } from "../../🧬️schema/📸️snapshot/🟦️.ts";

test("symbolic import cases agree with the snapshot schema", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(schema);
  const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/GeometryNode` });
  for (const entry of cases) {
    if (entry.value === null) continue;
    if (entry.status === "Invalid") {
      expect(validate(entry.value)).toBe(false);
      expect(() => parseGeometryNode(entry.value)).toThrow();
    } else {
      expect(validate(entry.value)).toBe(true);
      expect(parseGeometryNode(entry.value) as unknown).toEqual(entry.value);
    }
  }
});
