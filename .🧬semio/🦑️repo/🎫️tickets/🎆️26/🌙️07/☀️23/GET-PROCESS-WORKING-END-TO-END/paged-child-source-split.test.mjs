/** 📍️ Independent source-identity fixture and crate-boundary check. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
const fixture = JSON.parse(readFileSync(root + "🪆️children/📍️query-frame/🔐️root-source.json", "utf8"));
const validate = new Ajv().compile({ type: "object", required: ["parent", "issuer", "snapshot", "generation", "revisionByte", "cases"], properties: { parent: { type: "string", minLength: 1 }, cases: { type: "array", minItems: 2 } } });
assert.ok(validate(fixture));
for (const row of fixture.cases) {
  const matches = ["parent", "issuer", "snapshot", "generation", "revisionByte"].every(key => row[key] === fixture[key]);
  assert.equal(matches, row.accepted, row.name);
}
const app = readFileSync(root + "📥️staging/🧬️composer-api/🦀️.rs", "utf8");
const child = readFileSync(root + "🪆️children/📍️query-frame/📄️paged-query.rs", "utf8");
assert.match(app, /children_paged_query::child_row_with_paged_query_paid/);
assert.match(child, /owns_read\(read\)/);
assert.match(child, /child_restore_row_paged/);
assert.match(child, /root_source_matches_all_neutral_identity_axes/);
console.log(`Paged child owner retains ${fixture.cases.length} independent source identity cases`);
