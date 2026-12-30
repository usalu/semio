import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

test("cached envelope reads without scheduling or preparing", () => {
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🗃️geometry-cache/🦀️.rs", import.meta.url), "utf8");
  const start = source.indexOf("pub fn cached_envelope_for(");
  assert.ok(start >= 0);
  const body = source.slice(start, source.indexOf("\n}", start));
  assert.match(body, /state\.entries\.get/);
  assert.doesNotMatch(body, /held\(|\.hold\(|\.prepare\(|\.insert\(/);
  const contributed = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🧩️contributed/🦀️.rs", import.meta.url), "utf8");
  const begin = contributed.indexOf("pub fn module_fingerprint_if_ready(");
  const lookup = contributed.slice(begin, contributed.indexOf("\n}", begin));
  assert.match(lookup, /SHIPPED_SOURCES\.get\(\)\?/);
  assert.doesNotMatch(lookup, /get_or_init|shipped_sources\(/);
});
