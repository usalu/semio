import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {parseTree, type Node, type ParseError} from "jsonc-parser";
import schema from "./native-json-route.schema.json";
const cases = await Bun.file(process.argv[2]!).json();
const validate = new Ajv().compile(schema);
assert.ok(validate(cases), JSON.stringify(validate.errors));
const base = await Bun.file(process.argv[3]!).text();
assert.ok(base.includes('"name":"BESTEST 600"') && base.includes('"north_axis_deg":0.0'));
function strict(node: Node): boolean {
  if (node.type === "number") return Number.isFinite(node.value);
  if (node.type === "object") {
    const keys = new Set<string>();
    for (const property of node.children ?? []) {
      const [key, value] = property.children ?? [];
      if (key?.type !== "string" || keys.has(key.value) || !value || !strict(value)) return false;
      keys.add(key.value);
    }
    return true;
  }
  return (node.children ?? []).every(strict);
}
for (const row of cases) {
  const model = base.replace('"name":"BESTEST 600"', row.nameMember).replace('"north_axis_deg":0.0', '"north_axis_deg":' + row.axis);
  const source = row.prefix + '{"schema":"energy.model","model":' + model + ',"referencedModel":null,"weatherLink":null,"portableWeather":null}' + row.suffix;
  const bytes = new TextDecoder("utf-8", {fatal: true}).decode(new TextEncoder().encode(source));
  const errors: ParseError[] = [];
  const parsed = parseTree(bytes, errors, {disallowComments: true, allowTrailingComma: false});
  const accepted = errors.length === 0 && !!parsed && strict(parsed);
  assert.equal(accepted, row.expectedName !== null, row.label);
  if (accepted) {
    const value = JSON.parse(bytes);
    assert.equal(value.model.name, row.expectedName, row.label);
    assert.equal(value.model.site.north_axis_deg === row.expectedNorth, true, row.label);
  }
}
console.log(JSON.stringify({scenarios: cases.length, independent: "Ajv and jsonc-parser with semantic JSON checks"}));
