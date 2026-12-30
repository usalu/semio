import fs from "node:fs";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const module = "🧰️framework/🔨️modules/🌱️value/📦️paged/🦀️.rs";
const source = fs.readFileSync(process.argv[2] ?? module, "utf8");
const start = source.indexOf("    pub fn to_vec_owner(&self) -> Vec<u8> {");
assert.notEqual(start, -1, "original byte owner conversion");
const end = source.indexOf("\n    }\n", start);
assert.ok(end > start);
const method = source.slice(start, end + 6);
const root = new URL(".", import.meta.url);
const fixture = JSON.parse(fs.readFileSync(new URL("paged-byte-copy-cases.json", root), "utf8"));
const binary = fileURLToPath(new URL("🗑️generated/paged-byte-copy-witness", root));
const cases = fixture.map(({ length, page }) => "(" + length + "," + page + ")").join(",");
const rust = [
  "use std::cell::Cell;",
  "use std::io::Write;",
  "struct PagedBytes { pages: Vec<Vec<u8>>, lookups: Cell<usize>, len: usize, page: usize }",
  "impl PagedBytes {",
  "    fn len(&self) -> usize { self.len }",
  "    fn contiguous_at(&self, index: usize) -> Option<&[u8]> {",
  "        self.lookups.set(self.lookups.get() + 1);",
  "        self.pages.get(index/self.page).and_then(|page| page.get(index%self.page..))",
  "    }",
  "    fn iter(&self) -> impl ExactSizeIterator<Item=u8> + '_ {",
  "        (0..self.len).map(|offset| self.contiguous_at(offset).expect(\"extant page\")[0])",
  "    }",
  method,
  "}",
  "fn main() {",
  "    let mut output = std::io::stdout().lock();",
  "    for (len,page) in [" + cases + "] {",
  "        let raw: Vec<_> = (0..len).map(|index| (index*137 + index/257) as u8).collect();",
  "        let owner = PagedBytes { pages: raw.chunks(page).map(|bytes| bytes.to_vec()).collect(), lookups: Cell::new(0), len, page };",
  "        let copied = owner.to_vec_owner();",
  "        assert_eq!(copied.len(),len);",
  "        assert_eq!(copied.capacity(),len);",
  "        output.write_all(&copied).unwrap();",
  "        eprintln!(\"{}\",owner.lookups.get());",
  "    }",
  "}",
].join("\n");
const built = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", binary, "-"], { input: rust, encoding: "utf8" });
assert.equal(built.status, 0, built.stderr || String(built.error));
const run = spawnSync(binary, [], { maxBuffer: 8 * 1024 * 1024 });
assert.equal(run.status, 0, String(run.stderr) || String(run.error));
const expected = Buffer.concat(fixture.map(({ length }) => {
  const part = Buffer.alloc(length);
  for (let index = 0; index < part.length; index += 1) part[index] = (index * 137 + Math.floor(index / 257)) & 255;
  return part;
}));
assert.deepEqual(run.stdout, expected, "octets must match independent Buffer generation");
const navigations = String(run.stderr).trim().split("\n").map(Number);
assert.deepEqual(navigations, fixture.map(({ length, page }) => Math.ceil(length / page)), "one tree lookup per backing page");
console.log(JSON.stringify({ cases: fixture.length, byteCount: run.stdout.length,
  lookupCount: navigations.reduce((sum, count) => sum + count, 0) }));
