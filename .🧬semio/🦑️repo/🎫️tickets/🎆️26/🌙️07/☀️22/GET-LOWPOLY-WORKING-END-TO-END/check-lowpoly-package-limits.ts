import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { strToU8, unzipSync, zipSync } from "fflate";

const checkout = resolve(process.argv[2] ?? ".");
const generated = resolve(import.meta.dir, "🗑️generated/zip-uri");
mkdirSync(generated, { recursive: true });

const zipModule = "🧰️framework/🔨️modules/🗜️deflate";
const gltfIo = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io";
const zipFixture = await Bun.file(resolve(zipModule, "🧪️tests/🧫️fixtures/🎒️zip-archive-cases/🔣️.json")).json();
const uriFixture = await Bun.file(resolve(gltfIo, "🧪️tests/🧫️fixtures/🌐️data-uri/🔣️.json")).json();

const quote = (value: string) => JSON.stringify(value);
const take = (source: string, start: string, end: string) => {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert(from >= 0 && to > from, start);
  return source.slice(from, to);
};

const archives = zipFixture.archives.map(({ entries }: { entries: { name: string; text: string }[] }, index: number) => {
  const table = Object.fromEntries(entries.map(({ name, text }) => [name, strToU8(text)]));
  const bytes = zipSync(table, { level: 0 });
  assert.equal(Object.keys(unzipSync(bytes)).length, entries.length);
  const filename = resolve(generated, `archive-${index}.zip`);
  return Bun.write(filename, bytes).then(() => `(include_bytes!(${quote(filename)}) as &[u8],${entries.length}usize)`);
});
const uriCases = uriFixture.cases.map(({ mime, text, uri }: { mime: string; text: string; uri: string }) => {
  assert.equal(uri, `data:${mime};base64,${Buffer.from(text).toString("base64")}`);
  return `(${quote(mime)},${quote(text)},${quote(uri)})`;
});
const zipper = await Bun.file(resolve(checkout, zipModule, "🎒️zip/🦀️.rs")).text();
const uri = await Bun.file(resolve(checkout, gltfIo, "🦀️.rs")).text();
const program = [
  "use std::alloc::{GlobalAlloc, Layout, System};",
  "use std::sync::atomic::{AtomicUsize, Ordering};",
  "struct Counted; static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);",
  "unsafe impl GlobalAlloc for Counted { unsafe fn alloc(&self, layout: Layout) -> *mut u8 { ALLOCATIONS.fetch_add(1, Ordering::Relaxed); unsafe { System.alloc(layout) } } unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { unsafe { System.dealloc(pointer, layout) } } }",
  "#[global_allocator] static ALLOCATOR: Counted = Counted;",
  "#[derive(Debug, Clone, PartialEq, Eq)] struct DeflateError;",
  "fn inflate(_: &[u8], _: usize) -> Result<Vec<u8>, DeflateError> { panic!(\"fixture uses stored entries\") }",
  take(zipper, "const LOCAL_HEADER", "fn narrow_u32"),
  zipper.slice(zipper.lastIndexOf("#[derive", zipper.indexOf("pub struct ZipEntryHeader")), zipper.indexOf("#[cfg(test)]")),
  take(uri, "const B64_TABLE", "//#endregion 🔖️Base64"),
  `fn main() {
    for (bytes, count) in [${(await Promise.all(archives)).join(",")}] {
      let archive = ZipArchive::parse_with_entry_limit(bytes, count).unwrap();
      assert_eq!(archive.entries().len(), count);
      assert_eq!(ZipArchive::parse(bytes).unwrap().entries().len(), count);
      for entry in archive.entries() { assert!(archive.read_entry(entry, usize::MAX).is_ok()); }
      if let Some(maximum) = count.checked_sub(1) {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let refused = ZipArchive::parse_with_entry_limit(bytes, maximum);
        let after = ALLOCATIONS.load(Ordering::Relaxed);
        assert!(matches!(refused, Err(ZipArchiveError::EntryLimit { count: actual, maximum: limit }) if actual == count && limit == maximum));
        assert_eq!(after, before);
      }
    }
    for (mime, text, expected) in [${uriCases.join(",")}] {
      assert_eq!(data_uri_encoded_len(mime, text.len()), Some(expected.len()));
      assert_eq!(try_encode_data_uri(mime, text.as_bytes()).as_deref(), Some(expected));
      assert_eq!(decode_data_uri(expected).unwrap(), text.as_bytes());
    }
    assert_eq!(data_uri_encoded_len("image/png", usize::MAX), None);
  }`,
].join("\n");
const binary = resolve(generated, process.platform === "win32" ? "witness.exe" : "witness");
const compiled = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", "-o", binary, "-"], { stdin: Buffer.from(program), stderr: "pipe" });
assert.equal(compiled.exitCode, 0, compiled.stderr.toString());
const checked = Bun.spawnSync([binary], { stderr: "pipe" });
assert.equal(checked.exitCode, 0, checked.stderr.toString());
console.log("Rust ZIP bounds agree with fflate for three archives, including allocation-free refusal. Five data URIs match the Buffer oracle.");
