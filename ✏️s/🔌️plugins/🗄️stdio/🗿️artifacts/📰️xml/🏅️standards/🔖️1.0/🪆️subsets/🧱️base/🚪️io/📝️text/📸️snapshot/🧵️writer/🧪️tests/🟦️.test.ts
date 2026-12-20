import { expect, test } from "bun:test";
import { SaxesParser } from "saxes";
import Ajv2020 from "ajv/dist/2020";
import schema from "../🧬️schema/🔣️.schema.json";

const validate = new Ajv2020().compile(schema);
const rows = (await Bun.file(new URL("../🧪️fixtures/🔣️.tsv", import.meta.url)).text()).split("\n").filter(Boolean);

function events(xml: string): unknown[] {
  const parser = new SaxesParser();
  const result: unknown[] = [];
  let depth = 0;
  parser.on("opentag", tag => { depth++; result.push(["open", tag.name, tag.attributes]); });
  parser.on("closetag", tag => { result.push(["close", tag.name]); depth--; });
  parser.on("text", text => { if (depth) result.push(["text", text]); });
  parser.on("cdata", text => result.push(["cdata", text]));
  parser.on("comment", text => result.push(["comment", text]));
  parser.on("processinginstruction", value => result.push(["pi", value]));
  parser.on("doctype", value => result.push(["doctype", value]));
  parser.write(xml).close();
  return result;
}

test("independent XML parser preserves canonical document fixtures", () => {
  for (const row of rows) {
    const fields = row.split("\t");
    expect(validate(fields)).toBe(true);
    const [input, output] = fields.map(hex => Buffer.from(hex, "hex").toString());
    expect(events(output)).toEqual(events(input));
  }
});
