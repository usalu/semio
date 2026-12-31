import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {SaxesParser} from "saxes";
import schema from "./gbxml-root-route.schema.json";
const fixture = await Bun.file(process.argv[2]!).json() as {kind: string; xml: string; local: string; uri: string; accepted: boolean}[];
const validate = new Ajv().compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const oldFindings: string[] = [];
for (const row of fixture) {
  const parser = new SaxesParser({ xmlns: true });
  let root: {local: string; uri: string} | undefined;
  parser.on("opentag", ({local, uri}) => root ??= {local, uri});
  parser.write(row.xml).close();
  assert.deepEqual(root, {local: row.local, uri: row.uri}, row.kind);
  assert.equal(root!.local === "gbXML" && (!root!.uri || root!.uri === "http://www.gbxml.org/schema"), row.accepted, row.kind);
  if (row.xml.trimStart().startsWith("<") && row.xml.includes("<gbXML") !== row.accepted) oldFindings.push(row.kind);
}
assert.deepEqual(oldFindings, ["prefixed root", "nested root lookalike", "comment lookalike", "root name suffix", "foreign default namespace"]);
console.log(JSON.stringify({vectors: fixture.length, oldSubstringDisagreements: oldFindings}));
