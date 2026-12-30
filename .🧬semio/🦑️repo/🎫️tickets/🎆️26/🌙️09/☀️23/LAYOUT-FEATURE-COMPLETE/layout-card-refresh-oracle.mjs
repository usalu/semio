import assert from "node:assert/strict";
import { readFileSync, mkdirSync, rmSync, mkdtempSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { SaxesParser } = require("saxes");
const sharp = require("sharp");
const fixture = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️card-refresh/🔣️.json";
const { card, settledFill } = JSON.parse(readFileSync(fixture, "utf8"));
const firstTurnBudget = 32 * 256;
const parser = new SaxesParser();
let comments = 0;
const elements = [];
parser.on("comment", () => { comments += 1; });
parser.on("opentag", ({ name }) => elements.push(name));
parser.write(card.svgOpen + card.comment.repeat(firstTurnBudget));
assert.deepEqual(elements, ["svg"]);
parser.write(card.comment.repeat(card.comments - firstTurnBudget) + card.svgClose).close();
assert.deepEqual(elements, ["svg", "rect"]);
assert.equal(comments, card.comments);

const svg = card.svgOpen + card.comment.repeat(card.comments) + card.svgClose;
const { data, info } = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([info.width, info.height], card.bounds.slice(2, 4));
assert.deepEqual([...data.subarray(0, 4)], settledFill.map(channel => Math.round(channel * 255)));
console.log("Saxes and Sharp verified the interrupted SVG input and the settled card color.");

if (process.argv[2] === "--native") {
  const ticket = dirname(fileURLToPath(import.meta.url));
  const root = resolve("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card");
  const toolchain = readFileSync("rust-toolchain.toml", "utf8").match(/channel = "([^"]+)"/)[1];
  const rustc = execFileSync("repo", ["tools", "exec", "--light", "--language=en", "rustup", "--", "which", "--toolchain", toolchain, "rustc"], { encoding: "utf8" })
    .split(/\r?\n/).find(line => line.endsWith("/rustc") || line.endsWith("\\rustc.exe"));
  assert.ok(rustc);
  const generated = join(ticket, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const dir = mkdtempSync(join(generated, "card-refresh-"));
  const contract = "semio_s_artifact_layout_card";
  const vector = "semio_s_artifact_layout_card_vector";
  const registry = "semio_s_artifact_layout_card_registry";
  const lib = name => join(dir, "lib" + name + ".rlib");
  const compile = args => execFileSync(rustc, ["--edition=2021", ...args], { stdio: "inherit" });
  try {
    compile(["--crate-type=rlib", "--crate-name", contract, "-o", lib(contract), join(root, "🦀️.rs")]);
    compile(["--crate-type=rlib", "--crate-name", vector, "--extern", contract + "=" + lib(contract), "-o", lib(vector), join(root, "🧩️extensions/📐️vector/🦀️.rs")]);
    const probe = join(dir, process.platform === "win32" ? "probe.exe" : "probe");
    compile(["--crate-name", "probe", "-L", "dependency=" + dir, "--extern", contract + "=" + lib(contract), "--extern", vector + "=" + lib(vector), "-o", probe, join(ticket, "layout-card-refresh-probe.rs")]);
    assert.deepEqual(JSON.parse(execFileSync(probe, { input: svg, encoding: "utf8" })), settledFill);
    console.log("The native Layout vector job agreed with Saxes and Sharp.");
    compile(["--crate-type=rlib", "--crate-name", registry, "-L", "dependency=" + dir, "--extern", contract + "=" + lib(contract), "--extern", vector + "=" + lib(vector), "-o", lib(registry), join(ticket, "layout-card-test-registry.rs")]);
    const host = resolve(root, "../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🃏️card-host/🦀️.rs");
    compile(["--test", "--crate-name", "layout_card_host", "-L", "dependency=" + dir, "--extern", contract + "=" + lib(contract), "--extern", registry + "=" + lib(registry), "-o", probe, host]);
    const report = execFileSync(probe, ["--exact", "tests::running_jobs_are_counted_bounded_and_swept"], { encoding: "utf8" });
    assert.match(report, /1 passed; 0 failed/);
    console.log("The Layout card-host ownership and retirement test passed.");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
