import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";

const ticket = new URL("./", import.meta.url);
const root = new URL("../../../../../../../", ticket);
const project = new URL("🗑️generated/native-pdf-flow/", ticket);
const tender = new URL("✏️s/🔌️plugins/📑️tender/", root);
const input = JSON.parse(await readFile(new URL("formats/tests/tender.json", tender), "utf8"));
input.commercial = JSON.parse(await readFile(new URL("🗿️artifacts/tendering/🧪️tests/commercial.json", tender), "utf8")).warnings;
const paragraphs = Array.from({ length: 60 }, () => "Bodenbeläge, Fugen und Dämmung ².");
input.items[1].description = paragraphs.join("\r\n");
const source = JSON.stringify(input);
const fontFile = new URL("🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf", root);
const font = opentype.parse(Uint8Array.from(await readFile(fontFile)).buffer);
const advances = Object.fromEntries([...new Set([
  ...source, ...Array.from({ length: 95 }, (_, index) => String.fromCodePoint(index + 32)), ..."äöüÄÖÜéè·×²",
])].filter(scalar => font.charToGlyphIndex(scalar) !== 0).map(
  scalar => [scalar, font.getAdvanceWidth(scalar, 12, { kerning: false, features: {} })],
));

await mkdir(project, { recursive: true });
const manifest = new URL("Cargo.toml", project);
const model = new URL("🗿️artifacts/tendering/📦️packages/🦀️rust/", tender);
await writeFile(manifest, `
[package]
name = "native-pdf-flow-laws"
version = "0.1.0"
edition = "2021"

[workspace]

[[bin]]
name = "native-pdf-flow-laws"
path = "main.rs"

[dependencies]
semio-tendering = { path = ${JSON.stringify(fileURLToPath(model))} }
serde_json = "1"
`);
await writeFile(new URL("main.rs", project), `
use semio_tendering::{Tender, flow_tender, PdfFlowCursor, PdfFlowStep};
use serde_json::{Value, json};
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let tender = Tender::decode(&bytes).unwrap();
    let metrics: Value = serde_json::from_slice(&std::fs::read(&args[2]).unwrap()).unwrap();
    let localized: Vec<_> = [false, true].into_iter().map(|locale| {
        let measure = |scalar: char| metrics[scalar.to_string()].as_f64();
        let reference = flow_tender(&tender, locale, 20, measure, || Ok(())).unwrap();
        let mut cursor = PdfFlowCursor::new(&tender, locale, 20, || Ok(())).unwrap();
        let mut pages = Vec::new();
        loop {
            match cursor.advance(17, measure).unwrap() {
                PdfFlowStep::Pending => {}
                PdfFlowStep::Page(page) => pages.push(page),
                PdfFlowStep::Complete => break,
            }
        }
        assert_eq!(pages, reference);
        pages.into_iter().map(|page| page.lines.into_iter()
            .map(|line| json!({"id":line.id,"text":line.text,"x":line.x,"y":line.y,"width":line.width}))
            .collect::<Vec<_>>()).collect::<Vec<_>>()
    }).collect();
    std::fs::write(&args[3], serde_json::to_vec(&localized).unwrap()).unwrap();
}
`);
const files = ["tender.json", "font-advances.json", "pages.json"].map(name => fileURLToPath(new URL(name, project)));
await writeFile(files[0], source);
await writeFile(files[1], JSON.stringify(advances));
const run = spawnSync("sh", [fileURLToPath(new URL("native-types-cargo.sh", ticket)), "run", "--offline", "-j1", "--manifest-path", fileURLToPath(manifest), "--", ...files], {
  cwd: fileURLToPath(root),
  env: {
    ...process.env,
    NATIVE_TYPES_TARGET: fileURLToPath(new URL("🗑️generated/native-types/tendering", ticket)),
    CARGO_PROFILE_DEV_DEBUG: "0",
    CARGO_INCREMENTAL: "0",
  },
  stdio: "inherit",
});
if (run.error) throw run.error;
assert.equal(run.status, 0);

const locales = JSON.parse(await readFile(files[2], "utf8"));
for (const [index, pages] of locales.entries()) {
  assert.ok(pages.length > 1);
  const lines = pages.flat();
  for (const { text, x, y, width } of lines) {
    const measured = font.getAdvanceWidth(text, 12, { kerning: false, features: {} });
    assert.ok(measured <= width + 0.000001, text);
    assert.ok(x >= 36 && x + width <= 559 && y >= 36 && y <= 776);
  }
  assert.equal(lines.filter(line => line.id === "row-1-description").map(line => line.text).join(""), paragraphs.join(""));
  for (const [warningIndex, warning] of input.commercial.entries()) {
    const text = lines.filter(line => line.id === "tender-commercial-warning-" + warningIndex).map(line => line.text).join("");
    assert.equal(text, warning.replace(/\r\n|\r|\n/gu, ""));
  }
  const total = lines.find(line => line.id === "total-gross");
  assert.match(total.text, index === 0 ? /^CHF \d+\.\d{2}$/u : /^CHF \d+,\d{2}$/u);
}
console.log("Native Tender PDF flow agreed with OpenType.js metrics and preserved all paragraph text in both locales.");
