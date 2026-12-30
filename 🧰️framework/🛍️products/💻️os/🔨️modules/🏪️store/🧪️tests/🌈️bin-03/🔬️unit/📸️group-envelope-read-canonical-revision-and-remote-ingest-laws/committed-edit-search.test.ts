import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./committed-edit-search.schema.json";
import law from "./committed-edit-search.json";

test("candidate identity and scope follow the neutral cases", () => {
  expect(new Ajv2020().compile(schema)(law)).toBe(true);
  for (const row of law.cases) {
    const result = row.change === "document" || row.change === "schema" ? "refused" : row.change === "none" ? "candidate" : "absent";
    expect(result).toBe("refused" in row ? "refused" : row.candidate ? "candidate" : "absent");
  }
});
