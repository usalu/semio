import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { SaxesParser } from "saxes";
import fixtures from "../🧪️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.schema.json";

test("XML escaping matches the shared fixture and independent parser", () => {
  expect(new Ajv2020().validate(schema, fixtures)).toBe(true);
  const witness = process.env.SEMIO_XML_ESCAPE_WITNESS;
  expect(witness).toBeTruthy();
  for (const row of fixtures) {
    const result = Bun.spawnSync([witness!, row.mode, row.input, row.output]);
    expect(result.exitCode).toBe(0);
    let value = "";
    const parser = new SaxesParser();
    parser.on("opentag", tag => { if (row.mode === "attribute") value = String(tag.attributes.value); });
    parser.on("text", text => { if (row.mode === "text") value += text; });
    parser.write(row.mode === "attribute" ? `<x value="${row.output}"/>` : `<x>${row.output}</x>`).close();
    expect(value).toBe(row.input);
  }
});
