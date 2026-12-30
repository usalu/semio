import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./ifc-global-id-search.schema.json";
import vector from "./ifc-global-id-search.json";

test("GlobalId search vectors meet the neutral contract", () => {
  const validate = new Ajv2020().compile(schema);
  expect(validate(vector)).toBe(true);
  for (const row of vector.rows) expect(row.guid).toMatch(/^[0-3][0-9A-Za-z_$]{21}$/u);
});
