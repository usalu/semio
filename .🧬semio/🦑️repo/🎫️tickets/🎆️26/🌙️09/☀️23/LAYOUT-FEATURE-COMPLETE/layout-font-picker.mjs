/** 🖋️ Compares the authored inspector choices with the bundled font faces. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const owner = join(editor, "📌️panels/🔍️inspection");
const fonts = join(editor, "⚙️engine/🎬️scene/🔤️text-fonts");
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/font-picker.json"), "utf8"));
const catalog = JSON.parse(readFileSync(join(fonts, "📦️catalog/🔣️.json"), "utf8"));
const expectedFamilies = catalog.fonts.filter(row => /^(?:LayoutSans|Sans|Serif|Mono)$/u.test(row.role)).map(row => {
  const bytes = readFileSync(row.path);
  const face = opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  return row.role === "LayoutSans" ? "Layout Sans" : face.names.fontFamily.en;
});
assert.deepEqual(expectedFamilies, fixture.families);
const inspector = readFileSync(join(owner, "🦀️.rs"), "utf8");
assert.equal(inspector.match(/style_font_row\(&style\.id,/gu)?.length ?? 0, 2, "Both mounted style controls must expose a font picker");
const picker = inspector.match(/^fn style_font_options[\s\S]*?^\}/mu)?.[0];
const catalogSource = readFileSync(join(fonts, "🦀️.rs"), "utf8");
const names = catalogSource.match(/^pub const TEXT_FONT_FAMILIES[^;]*;[^;]*;/mu)?.[0];
const lookup = catalogSource.match(/^pub fn font_family_index[\s\S]*?^\}/mu)?.[0];
assert.ok(names && lookup && picker);

const expected = [];
const cases = [];
for (const inherit of Object.values(fixture.inherit)) {
  for (const style of fixture.styles) {
    const selection = style.family ?? "";
    const missing = selection !== "" && !expectedFamilies.includes(selection);
    assert.equal(missing, style.retainMissing);
    expected.push([
      ...(style.character ? [["", inherit]] : []),
      ...expectedFamilies.map(family => [family, family]),
      ...(missing ? [[selection, selection]] : []),
    ]);
    cases.push(`check(${JSON.stringify(selection)}, ${style.character ? `Some(${JSON.stringify(inherit)})` : "None"});`);
  }
}
const generated = fileURLToPath(new URL("./🗑️generated/font-picker", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "font-picker.exe" : "font-picker");
writeFileSync(rust, `${names}\n${lookup}\n${picker}\nfn check(value: &str, inherit: Option<&str>) {
    for (id, label) in style_font_options(value, inherit) { println!("{id}\\t{label}"); }
    println!(".");
}\nfn main() { ${cases.join("\n")} }`);
execFileSync("rustc", ["--edition=2024", rust, "-o", binary]);
const result = execFileSync(binary, { encoding: "utf8" }).split(/\.\r?\n/u).slice(0, -1).map(group => group.trimEnd().split(/\r?\n/u).map(row => row.split("\t")));
assert.deepEqual(result, expected);
console.log(JSON.stringify({ cases: result.length, expectedFamilies }));
