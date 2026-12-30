/** 🔤️ Verifies the production Rust Unicode projection against the TypeScript implementation and independent PDF readers. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const dir = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding";
const unicode = resolve(dir, "🔤️unicode");
const fixture = JSON.parse(readFileSync(join(unicode, "🧪️tests/planes.json"), "utf8"));
const { pdfUnicodeProjection, pdfUnicodeBlock } = await import(pathToFileURL(join(unicode, "🟦️.ts")).href);
const { unicodeText } = await import(pathToFileURL(resolve(dir, "🧪️tests/oracles.mjs")).href);
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(root, { recursive: true });
const staging = mkdtempSync(join(root, "pdf-planes-"));
try {
  const rust = join(staging, "witness.rs");
  const bin = join(staging, process.platform === "win32" ? "witness.exe" : "witness");
  writeFileSync(rust, `
  #[path = ${JSON.stringify(join(unicode, "🦀️.rs"))}] mod unicode;
  use unicode::*;
  fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args[0] == "block" {
      if let Some(block) = plane_block(args[1].parse().unwrap(), args[2].parse().unwrap()) {
        print!("{block}");
      }
      return;
    }
    let mut usage = PlaneUsage::default();
    let mut segments: Vec<(usize, String)> = Vec::new();
    for scalar in args[1].chars() {
      let (plane, code) = usage.record(scalar);
      if segments.last().is_none_or(|(last, _)| *last != plane) { segments.push((plane, String::new())); }
      use std::fmt::Write as _;
      write!(segments.last_mut().unwrap().1, "{code:04X}").unwrap();
    }
    let fonts = usage.fonts(20);
    println!("{fonts}");
    for (plane, codes) in segments { println!("{plane} {codes}"); }
    for plane in 0..=16 {
      let Some((mut at, mut block)) = usage.next_block(plane, 0) else { continue; };
      println!(":plane {plane}");
      print!("{}", PlaneCMap(plane));
      loop {
        print!("{block}");
        let Some((next, range)) = usage.next_block(plane, at + 1) else { break; };
        at = next;
        block = range;
      }
      print!("{PDF_UNICODE_SUFFIX}");
    }
  }`);
  execFileSync("rustc", ["--edition=2021", "-A", "dead_code", rust, "-o", bin], { stdio: "inherit" });
  for (const row of fixture.blocks) {
    const actual = execFileSync(bin, ["block", String(row.plane), String(row.block)], { encoding: "utf8" });
    if (row.target) {
      const expected = Buffer.from(String.fromCodePoint(row.plane << 16 | row.block << 8), "utf16le").swap16().toString("hex").toUpperCase();
      assert.equal(expected, row.target);
    }
    assert.equal(actual, pdfUnicodeBlock(row.plane, row.block) ?? "");
  }
  for (const [index, run] of fixture.runs.entries()) {
    const emitted = execFileSync(bin, ["text", run], { encoding: "utf8" }).split(/^:plane /mu);
    const [fonts, ...segments] = emitted.shift().trimEnd().split("\n");
    const projection = {
      segments: segments.map(line => {
        const [plane, codes] = line.split(" ");
        return { plane: Number(plane), codes };
      }),
      maps: emitted.map(block => {
        const [plane, ...lines] = block.split("\n");
        return { plane: Number(plane), unicode: lines.join("\n") };
      }),
    };
    assert.deepEqual(projection, pdfUnicodeProjection(run));
    assert.equal(await unicodeText(projection), run);
    const supplementary = projection.maps.filter(({ plane }) => plane > 0);
    assert.equal(fonts, "<< /F1 3 0 R" + supplementary.map(({ plane }, ordinal) => ` /F${plane + 1} ${20 + 3 * ordinal} 0 R`).join("") + " >>");
    if (index === 0) {
      const file = join(staging, "layout-planes.json");
      writeFileSync(file, JSON.stringify(projection));
      const witness = fileURLToPath(new URL("./layout-pdf-unicode-readers.mjs", import.meta.url));
      execFileSync("repo", ["tools", "exec", "--light", "--language=en", "node", "--", witness, file], { stdio: "inherit" });
    }
  }
  console.log(`Verified ${fixture.blocks.length} native Unicode blocks and ${fixture.runs.length} runs with PDF.js`);
} finally { rmSync(staging, { recursive: true, force: true }); }
