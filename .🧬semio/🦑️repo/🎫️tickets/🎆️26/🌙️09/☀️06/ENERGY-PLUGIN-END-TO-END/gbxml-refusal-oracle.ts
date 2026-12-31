import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {SaxesParser} from "saxes";
import schema from "./gbxml-refusal.schema.json";

const law = await Bun.file(process.argv[2]!).json();
const validate = new Ajv().compile(schema);
assert.ok(validate(law), JSON.stringify(validate.errors));
for (const row of law.cases) {
  let code = "energy.import.malformed-gbxml";
  try {
    const bytes = row.encoding === "utf8" ? Buffer.from(row.xml) :
      Buffer.concat([Buffer.from([0xff, 0xfe]), Buffer.from(row.xml, "utf16le"), Buffer.from([0])]);
    const parser = new SaxesParser({xmlns: true});
    let root: string | undefined;
    parser.on("opentag", ({local}) => { root ??= local; });
    parser.write(new TextDecoder(row.encoding === "utf8" ? "utf-8" : "utf-16le", {fatal: true}).decode(bytes)).close();
    assert.ok(root, row.label);
    code = root === "gbXML" ? "valid" : "energy.import.not-gbxml";
  } catch (error) {
    if (error instanceof assert.AssertionError) throw error;
  }
  assert.equal(code, row.code, row.label);
}
const source = await Bun.file(process.argv[3]!).text();
for (const [notice, copy] of Object.entries(law.labels) as [string, {en: string; de: string}][]) {
  assert.ok(source.includes(JSON.stringify(notice)), notice);
  assert.ok(source.includes(JSON.stringify(copy.en)) && source.includes(JSON.stringify(copy.de)), notice);
}
console.log("Saxes and Ajv independently verified " + law.cases.length + " XML refusals and two bilingual notices.");
