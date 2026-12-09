import { mkdtempSync, mkdirSync, writeFileSync, rmSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const library = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { ExamplesScript } = await import(library + "🎛️commands/📚️examples/🟦️.ts");

const P = "✏️s/🔌️plugins/🧪️demo";
const ART = `${P}/🗿️artifacts/📐️shape`;
const EX = `${ART}/📚️examples`;
const SLUG = "🎬️demo-session";
const crate = (name, role, lib) => `[package]\nname = "${name}"\n\n[package.metadata.semio]\nrole = "${role}"\nid = "${name}"\n\n[lib]\npath = "${lib}"\n`;
const pluginBase = { [`${P}/📦️packages/🦀️rust/Cargo.toml`]: crate("demo", "plugin", "../../🦀️.rs") };
const unit = (base, extra = {}) => ({ [`${base}/🦀️.rs`]: "//\n", [`${base}/🟦️.ts`]: "//\n", [`${base}/🖼️assets/🗣️a.dsl.semio`]: "x".repeat(100), [`${base}/🧪️tests/🦀️.rs`]: "//\n", [`${base}/🧪️tests/🟦️.ts`]: "//\n", ...extra });
const wired = (...targets) => ({ [`${P}/🦀️.rs`]: targets.map((target, i) => `#[path = "${target}"]\nmod m${i};\n`).join("") });
const surface = `${ART}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`;

const cases = [
  { id: "empty-repository", files: {}, runs: [["list"], ["verify"], ["verify", "demo"]] },
  { id: "usage-and-unknown", files: {}, runs: [[], ["help"], ["bogus"], ["list", "x", "y"]] },
  { id: "complete-unit", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), ...wired(`🗿️artifacts/📐️shape/📚️examples/${SLUG}/🦀️.rs`, `🗿️artifacts/📐️shape/📚️examples/${SLUG}/🧪️tests/🦀️.rs`) }, runs: [["list"], ["verify"], ["list", "demo"], ["list", "🧪️demo"], ["list", "nomatch"], ["verify", "demo"], ["verify", "🧪️demo"], ["verify", "other"]] },
  { id: "everything-wrong", files: { ...pluginBase, [`${P}/📚️examples/🎬️x/🦀️.rs`]: "//\n", [`${EX}/badslug/🦀️.rs`]: "//\n", [`${EX}/🎬️no-leaf/🖼️assets/🗣️a.dsl.semio`]: "y".repeat(100), [`${EX}/🎬️no-leaf/🧪️tests/🦀️.rs`]: "//\n", [`${EX}/🎬️plural/🦀️.rs`]: "//\n", [`${EX}/🎬️plural/🟦️.ts`]: "//\n", [`${EX}/🎬️plural/🎒️packs/x`]: "x", [`${EX}/🎬️plural/🖼️assets/🗣️zero.dsl.semio`]: "", [`${EX}/🎬️plural/🧪️tests/🟦️.ts`]: "//\n", [`${EX}/♻️reuse/🦀️.rs`]: "//\n", [`${P}/🗿️artifacts/🌐️nothing/🦀️.rs`]: "//\n", [`${P}/🗿️artifacts/🌐️empty/📚️examples/.keep`]: "" }, runs: [["verify"], ["verify", "demo"]] },
  { id: "surface-examples", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), ...unit(`${surface}/📚️examples/${SLUG}`), [`${surface}/📚️examples/🎬️lonely/🦀️.rs`]: "//\n", [`${ART}/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📚️examples/.keep`]: "" }, runs: [["list"], ["verify"]] },
  { id: "dead-and-empty-assets", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), [`${EX}/${SLUG}/🧪️tests/🦀️.rs`]: "//\n", [`${EX}/${SLUG}/🖼️assets/🔧️small.ops.semio`]: "tiny", [`${EX}/${SLUG}/🖼️assets/🔧️edge.ops.semio`]: "z".repeat(64), [`${EX}/${SLUG}/🖼️assets/🔧️big.ops.semio`]: "z".repeat(65), ...wired(`🗿️artifacts/📐️shape/📚️examples/${SLUG}/🦀️.rs`) }, runs: [["verify"], ["verify", "demo"], ["verify", "nomatch"]] },
  { id: "nested-glue-modules", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), [`${P}/🦀️.rs`]: `pub mod facade {\n    #[path = "🗿️artifacts/📐️shape/📚️examples/${SLUG}/🦀️.rs"]\n    mod leaf;\n    #[cfg(test)]\n    #[path = "x/🧪️tests/🦀️.rs"]\n    mod tests;\n}\n#[path = "🗿️artifacts/📐️shape/📚️examples/${SLUG}/🧪️tests/🦀️.rs"] pub mod t;\n` }, runs: [["verify"]] },
  { id: "framework-crate-is-low", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), "🧰️framework/🧱️core/📦️packages/🦀️rust/Cargo.toml": crate("core", "framework", "../../🦀️.rs"), "🧰️framework/🧱️core/🗿️artifacts/🔷️thing/🦀️.rs": "//\n", "🧰️framework/🧱️core/🦀️.rs": "//\n" }, runs: [["verify"], ["verify", "core"], ["verify", "demo"]] },
  { id: "second-plugin-and-sorting", files: { ...pluginBase, ...unit(`${EX}/${SLUG}`), "✏️s/🔌️plugins/🅰️alpha/📦️packages/🦀️rust/Cargo.toml": crate("alpha", "plugin", "../../🦀️.rs"), "✏️s/🔌️plugins/🅰️alpha/🗿️artifacts/🅱️beta/🦀️.rs": "//\n", "✏️s/🔌️plugins/🅰️alpha/🗿️artifacts/🅱️beta/📚️examples/🎬️Zed/🦀️.rs": "//\n", "✏️s/🔌️plugins/🅰️alpha/🗿️artifacts/🅱️beta/📚️examples/🎬️a-b/🦀️.rs": "//\n" }, runs: [["list"], ["list", "alpha"], ["verify"]] },
  { id: "crate-entry-paths", files: { "✏️s/🔌️plugins/🧪️demo/📦️packages/🦀️rust/Cargo.toml": "[package]\nname = \"demo\"\n[package.metadata.semio]\nrole = \"plugin\"\n[[bin]]\nname = \"x\"\npath = \"../../🛠️tool/🦀️.rs\"\n", "✏️s/🔌️plugins/🧪️demo/🛠️tool/🦀️.rs": "//\n", "✏️s/🔌️plugins/🧪️demo/🗿️artifacts/📐️shape/📚️examples/.keep": "" }, runs: [["verify"]] },
  { id: "no-declared-entry", files: { "✏️s/🔌️plugins/🧪️demo/📦️packages/🦀️rust/Cargo.toml": "[package]\nname = \"demo\"\n[package.metadata.semio]\nrole = \"plugin\"\n" }, runs: [["verify"], ["list"]] },
];

const out = [];
for (const spec of cases) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "semio-examples-oracle-")));
  for (const [path, content] of Object.entries(spec.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
  const results = [];
  for (const args of spec.runs) {
    const script = Object.create(ExamplesScript.prototype); script.root = root;
    const lines = { out: [], err: [] }; let code = 0;
    const log = console.log, error = console.error, exit = process.exit;
    console.log = (...a) => lines.out.push(a.join(" ")); console.error = (...a) => lines.err.push(a.join(" "));
    process.exit = (c) => { code = c ?? 0; throw new Error("__exit__"); };
    try { script.run(args); } catch (e) { if (e.message !== "__exit__") { lines.err.push("THROW " + e.message); code = 1; } }
    console.log = log; console.error = error; process.exit = exit;
    results.push({ args, code, out: lines.out, err: lines.err });
  }
  rmSync(root, { recursive: true, force: true });
  out.push({ id: spec.id, files: spec.files, runs: results });
}
writeFileSync(process.argv[2], JSON.stringify({ cases: out }, null, 1) + "\n");
console.log("cases", out.length);
