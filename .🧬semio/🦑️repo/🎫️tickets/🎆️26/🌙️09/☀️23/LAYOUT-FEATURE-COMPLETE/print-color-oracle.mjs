/** 🎛️ Checks live Layout print-color labels with Rust and independent JSON Schema rules. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const panel = join(root, "✏️editor/📌️panels/🚦️preflight");
const rows = JSON.parse(readFileSync(join(panel, "🧪️tests/🔬️unit/print-color.json"), "utf8"));
const expected = rows.map(row => row.warning);
const [mode, binary] = process.argv.slice(2);
if (mode === "--rust-source") {
  const source = readFileSync(join(panel, "🦀️.rs"), "utf8");
  const functions = source.match(/^fn (?:is_print_target|is_rgb_profile)\([\s\S]*?^\}/gmu);
  assert.equal(functions?.length, 2);
  const arg = value => value === null ? "None" : `Some(${JSON.stringify(value)})`;
  const cases = rows.map(row => `(${arg(row.target)}, ${arg(row.profile)}),`).join("\n");
  console.log(`${functions.join("\n")}
fn main() {
    let rows = [${cases}];
    for (target, profile) in rows {
        println!("{}", is_print_target(target) && is_rgb_profile(profile));
    }
}
`);
  process.exit(0);
}
assert.ok(mode === undefined || mode === "--check-binary" && binary);
const schema = JSON.parse(readFileSync(join(root, "🧬️schema/🧬️mutations/🖨️change-print-target/🧬️schema/🔣️.json"), "utf8"));
const descriptions = schema.properties.newPrintTarget["x-semio-ui"].description;
assert.deepEqual(Object.keys(descriptions).sort(), ["de", "en"]);
for (const label of Object.values(descriptions)) {
  assert.match(label, /cmyk-coated/);
  assert.doesNotMatch(label, /icc|output intent|ausgabeabsicht/i);
}

const ajv = new Ajv({ strict: false });
const mutation = ajv.compile(schema);
const target = ajv.compile({ type: "string", pattern: "^(?:print|cmyk|cmyk-[\\p{L}\\p{N}].*)$" });
const profile = ajv.compile({ type: "string", pattern: "^(?:rgb|srgb|adobe rgb|display[ -]p3)(?:$|[\\s(-])" });
const normalized = label => label?.trim().toLowerCase() ?? null;
assert.deepEqual(rows.map(row => {
  assert.ok(mutation({ newPrintTarget: row.target }));
  return target(normalized(row.target)) && profile(normalized(row.profile));
}), expected);
console.log(`Ajv agrees with all ${rows.length} print-preflight rows`);
if (binary) {
  const results = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u);
  assert.deepEqual(results, expected.map(String));
  console.log(`The production Rust classifiers agree with all ${rows.length} rows`);
}
