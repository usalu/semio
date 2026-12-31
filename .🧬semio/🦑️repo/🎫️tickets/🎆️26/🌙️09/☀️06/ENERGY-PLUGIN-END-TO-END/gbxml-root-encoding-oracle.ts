import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {SaxesParser} from "saxes";
import schema from "./gbxml-root-encoding.schema.json";
const cases = await Bun.file(process.argv[2]!).json();
const validate = new Ajv().compile(schema);
assert.ok(validate(cases), JSON.stringify(validate.errors));
let oldRejections = 0;
for (const row of cases) {
  const text = '<?xml version="1.0" encoding="' + row.declaration + '"?>' + row.element;
  const bytes = Buffer.concat([
    row.bom ? Buffer.from([255,254]) : Buffer.alloc(0),
    Buffer.from(text, "utf16le"),
    row.tail === "surrogate" ? Buffer.from([0,216]) : Buffer.alloc(0),
  ]);
  if (row.endian === "be") bytes.swap16();
  const physical = row.tail === "odd" ? Buffer.concat([bytes, Buffer.from([0])]) : bytes;
  let outcome = "invalid";
  try {
    const decoded = new TextDecoder("utf-16" + row.endian, {fatal: true}).decode(physical);
    const parser = new SaxesParser({xmlns: true});
    let actualRoot: "gbxml" | "foreign" | undefined;
    let conflict = false;
    parser.on("xmldecl", ({encoding}) => {
      conflict = encoding !== "UTF-16" && encoding !== "UTF-16" + row.endian.toUpperCase();
    });
    const foreign = Symbol();
    parser.on("opentag", ({local, uri}) => {
      if (actualRoot) return;
      actualRoot = local === "gbXML" && (!uri || uri === "http://www.gbxml.org/schema") ? "gbxml" : "foreign";
      if (actualRoot === "foreign") throw foreign;
    });
    try { parser.write(decoded).close(); }
    catch (error) { if (error !== foreign) throw error; }
    outcome = conflict ? "invalid" : actualRoot ?? "invalid";
  } catch {}
  assert.equal(outcome, row.outcome, row.kind);
  if (row.outcome === "gbxml" && !physical.toString("utf8").trimStart().startsWith("<?xml")) oldRejections++;
}
assert.equal(oldRejections, cases.filter((row: {outcome: string}) => row.outcome === "gbxml").length);
const imperial = (await Bun.file(process.argv[3]!).text()).replace("Two rooms", "Räum 🌿");
function elements(text: string): unknown[] {
  const events: unknown[] = [];
  const parser = new SaxesParser({xmlns: true});
  parser.on("opentag", ({local, uri, attributes}) => events.push([local, uri,
    Object.values(attributes).map(attr => [attr.local, attr.uri, attr.value])]));
  parser.on("text", value => {if (value.trim()) events.push(value);});
  parser.on("closetag", ({local, uri}) => events.push([local, uri]));
  parser.write(text).close();
  return events;
}
const expected = elements(imperial);
assert.ok(expected.includes("Räum 🌿"));
for (const endian of ["le", "be"] as const) {
  const bytes = Buffer.concat([Buffer.from([255,254]), Buffer.from(imperial.replace("UTF-8", "UTF-16"), "utf16le")]);
  if (endian === "be") bytes.swap16();
  assert.deepEqual(elements(new TextDecoder("utf-16" + endian, {fatal: true}).decode(bytes)), expected);
}
console.log(JSON.stringify({vectors: cases.length, currentUTF8FrontDoorRejects: oldRejections, imperialEvents: expected.length}));
