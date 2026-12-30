import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const folder = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels";
const guards = await readFile(join(folder, "🦀️.rs"), "utf8");
const fixture = JSON.parse(await readFile(join(folder, "🧫️fixtures", "🔣️cache-limit.json"), "utf8"));
const definitions = guards.match(/^enum Decoded [\s\S]*?^type Cached = [^\n]+;$/m)?.[0];
const placement = guards.match(/^fn place_in\([^\n]*\{\n[\s\S]*?^\}/m)?.[0];
if (!definitions || !placement) throw Error("Native cache declarations changed");
const side = value => value === null ? "None" : `Some(${value})`;
const rows = [];
for (const [index, { put, touch, expected }] of fixture.steps.entries()) {
  if (put) {
    const { key, kind, bytes } = put;
    const value = kind === "flat" ? `Decoded::Flat(Arc::new(RasterImage { pixels: vec![0; ${bytes}] }))` : `Decoded::Pages(Arc::new(PagedRaster { samples: vec![0; ${bytes / 4}] }))`;
    rows.push(`place_in(&mut entries, [${key}; 32], ${side(put.side)}, ${value}, ${fixture.limit});`);
  }
  if (touch) rows.push(`let at = entries.iter().position(|(key, side, _)| *key == [${touch.key}; 32] && *side == ${side(touch.side)}).unwrap(); let entry = entries.remove(at); entries.push(entry);`);
  const expectedRows = expected.map(([key, value, kind, bytes]) => `(${key}, ${side(value)}, "${kind}", ${bytes})`);
  rows.push(`assert_eq!(view(&entries), [${expectedRows.join(", ")}], "fixture step ${index + 1}");`);
}
const source = `use std::sync::Arc;
struct RasterImage { pixels: Vec<u8> }
struct PagedRaster { samples: Vec<u32> }
${definitions}
${placement}
fn view(entries: &[Cached]) -> Vec<(u8, Option<u32>, &'static str, usize)> {
    entries.iter().map(|(key, side, decoded)| (key[0], *side, match decoded { Decoded::Flat(_) => "flat", Decoded::Pages(_) => "pages" }, decoded.bytes())).collect()
}
#[test]
fn cache_admission() {
    let mut entries = Vec::new();
    ${rows.join("\n    ")}
}
`;
await writeFile(process.argv[2], source);
