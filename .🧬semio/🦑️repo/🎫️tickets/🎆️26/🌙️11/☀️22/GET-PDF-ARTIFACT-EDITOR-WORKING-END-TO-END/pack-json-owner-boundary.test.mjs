import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

const root = "🧰️framework/🔨️modules/🎒️pack/🔤️json";
const read = name => readFile(join(root, name), "utf8");

test("owned grammar shares the issuer of its opaque numeric array extent", async () => {
  const [core, facade, parser, issuer] = await Promise.all([
    read("🧱️core/🦀️.rs"), read("🦀️.rs"),
    read("🧮️parser-and-grammar-cursor/🦀️.rs"), read("📥️decode/🔢️u32/🦀️.rs"),
  ]);
  assert.match(core, /#\[path = "\.\.\/📥️decode\/🔢️u32\/🦀️\.rs"\]\nmod u32_array;\npub use u32_array::\{JsonNumberArraySpan, JsonU32ArrayCursor\};/u);
  assert.match(facade, /pub use semio_framework_pack_json_core::\*;/u);
  assert.doesNotMatch(facade, /mod u32_array;/u);
  assert.match(parser, /span: &crate::JsonNumberArraySpan<'_>/u);
  assert.match(issuer, /\n    fn finished\(source: &'a \[u8\], range: std::ops::Range<usize>\)/u);
  assert.match(issuer, /std::ptr::eq\(self\.source, source\)\.then\(\|\| self\.range\.clone\(\)\)/u);
});

test("bounded compact length is owned by the façade and uses the constant-time member projection", async () => {
  const [facade, coreWriter, bounded, object] = await Promise.all([
    read("🦀️.rs"), read("✍️text-writer/🦀️.rs"),
    read("✍️text-writer/📏️bounded-length/🦀️.rs"), read("🧱️object-and-value/🦀️.rs"),
  ]);
  assert.match(facade, /#\[path = "✍️text-writer\/📏️bounded-length\/🦀️\.rs"\]\nmod bounded_length;\npub use bounded_length::bounded_json_len;/u);
  assert.equal(coreWriter.includes("fn bounded_json_len"), false);
  assert.match(bounded, /let \(key, value\) = object\.member_at\(frame\.next\)\?;/u);
  assert.match(object, /pub fn member_at\([^)]+\)[^{]+\{\s*self\.0\.get\(index\)\.map/u);
});
