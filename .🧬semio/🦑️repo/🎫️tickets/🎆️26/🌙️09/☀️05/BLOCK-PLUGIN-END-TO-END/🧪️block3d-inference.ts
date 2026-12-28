import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import * as toml from "@iarna/toml";

const fixture = JSON.parse(readFileSync(new URL("./🧪️block3d-inference.json", import.meta.url), "utf8"));
const root = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/";
const subset = readFileSync(`${root}🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`, "utf8");
const producer = readFileSync(`${root}🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`, "utf8");
const manifest = toml.parse(readFileSync(`${root}📦️packages/🦀️rust/Cargo.toml`, "utf8")) as any;
assert.ok(manifest.dependencies[fixture.dependency]);
assert.match(subset, new RegExp(`use ${fixture.dependency.replaceAll("-", "_")} as ${fixture.alias};`));
for (const symbol of fixture.symbols) {
  assert.match(subset, new RegExp(`${fixture.alias}::${symbol}\\b`));
  assert.match(producer, new RegExp(`pub (?:struct|fn) ${symbol}\\b`));
}
assert.doesNotMatch(subset, /schema::inferences::/);
