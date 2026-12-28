import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { parse } from "smol-toml";

const fixture = JSON.parse(await readFile(new URL("./🧪️replay-feature.json", import.meta.url), "utf8"));
const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/";
const facade = parse(await readFile(new URL(base + "📦️packages/🦀️rust/Cargo.toml", import.meta.url), "utf8")) as any;
const derived = parse(await readFile(new URL(base + "🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml", import.meta.url), "utf8")) as any;
assert.ok(facade.features[fixture.feature].includes(fixture.forward));
assert.ok(Array.isArray(derived.features[fixture.feature]));
assert.equal((facade.features.default ?? []).includes(fixture.feature), fixture.defaultEnabled);
