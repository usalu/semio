/** 🧾️ Verifies that only the native conformance subject owns the mutation fixture bridge. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const mutationText = readFileSync(join(owner, "🚪️io/📝️text/🧬️mutations/🦀️.rs"), "utf8");
const fixture = readFileSync(join(owner, "🧪️tests/📐️mutate-layout-1/🦀️.rs"), "utf8");
const oracle = readFileSync(join(owner, "🧪️tests/📐️mutate-layout-1/🐍️.py"), "utf8");
const registry = JSON.parse(readFileSync(join(owner, "🔮️oracles/🔣️.json"), "utf8"));
assert.match(mutationText, /impl protocol::OpText for LayoutMutation/u);
for (const name of ["bridge_decode_pair", "apply_layout_mutation_json", "undo_layout_mutation_json"]) {
  assert.ok(!mutationText.includes(name), `The production mutation codec still includes ${name}`);
}
assert.ok(fixture.includes('cfg(feature = "sut")'));
assert.match(fixture, /apply_diff_cold\(outcome\.diff\(\), snapshot\)/u);
assert.match(fixture, /mutation\.inverse\(&base\)/u);
assert.ok(oracle.length > 500);
assert.ok(/subject::inverse\(kind\)\);/u.test(fixture), "The subject should register the inverse callback");
for (const name of ["semio-framework-pack-json", "semio-os-kernel", "semio-s-artifact-layout-layout-model"]) {
  const subject = registry.subjectHostPackages.find(pkg => pkg.package === name);
  assert.equal(subject.implementation, "rust");
  assert.match(readFileSync(join(subject.path, "Cargo.toml"), "utf8"), new RegExp(`^name = "${name}"$`, "mu"));
}
console.log("Conformance helpers stay in the fixture subject and use the registered typed stores");
