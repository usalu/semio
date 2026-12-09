import { writeFileSync, mkdirSync, mkdtempSync, rmSync, realpathSync } from "node:fs";
import { join, dirname } from "node:path";
import { tmpdir } from "node:os";
const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { discoverPackages, discoverPackageProblems } = await import(L + "🔍️discovery/🔭️repository-scan/🟦️.ts");
const { loadTaxonomy } = await import(L + "🔍️discovery/🔐️taxonomy-authority/🟦️.ts");
const O = "🧰️framework/🛍️products/🧪️demo/🔨️modules/🔧️alpha/";
const P = O + "📦️packages/";
const rustMarker = (role, id) => `[package]\nname = "demo"\nversion = "0.1.0"\n\n[package.metadata.semio]\nrole = "${role}"\n${id ? `id = "${id}"\n` : ""}`;
const nodeMarker = (role, id) => JSON.stringify({ name: "demo", version: "0.1.0", semio: { role, ...(id ? { id } : {}) } });
const T = O + "🎯️targets/🧊️wgpu/";
const cases = {
  empty: {},
  cleanRust: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha") },
  cleanTypescript: { [P + "🟦️typescript/package.json"]: nodeMarker("framework", "demo-ts") },
  cleanTargeted: { [T + "📦️packages/🦀️rust/Cargo.toml"]: rustMarker("library", "demo-wgpu") },
  manifestWithoutMarker: { [P + "🦀️rust/Cargo.toml"]: '[package]\nname = "demo"\nversion = "0.1.0"\n' },
  unknownRole: { [P + "🦀️rust/Cargo.toml"]: rustMarker("overlord") },
  unknownLang: { [P + "🦄️weird/file.txt"]: "x\n", [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha") },
  targetWithoutManifest: { [T + "📦️packages/🦀️rust/placeholder.txt"]: "x\n" },
  targetInsidePackage: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "🦀️rust/🎯️targets/🧊️wgpu/Cargo.toml"]: rustMarker("library", "demo-inner") },
  forbiddenImplementation: { [O + "⚡️implementations/🦀️.rs"]: "pub fn x() {}\n", [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha") },
  packagingViolation: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "🦀️rust/notes.txt"]: "x\n", [P + "🦀️rust/junk/readme.txt"]: "y\n" },
  packageImplementation: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "🦀️rust/🦀️.rs"]: "pub fn work(value: u32) -> u32 {\n    let mut total = 0;\n    for index in 0..value { total += index * 2; }\n    total\n}\n" },
  packageGlue: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "🦀️rust/🦀️.rs"]: 'pub use demo_alpha::api::*;\n#[path = "../../../🦀️.rs"]\nmod inner;\n' },
  packageGlueTypescript: { [P + "🟦️typescript/package.json"]: nodeMarker("framework", "demo-ts"), [P + "🟦️typescript/🟦️.ts"]: 'export * from "../../🟦️.ts";\nexport { alpha } from "../../🔧️a/🟦️.ts";\n' },
  implementationTypescript: { [P + "🟦️typescript/package.json"]: nodeMarker("framework", "demo-ts"), [P + "🟦️typescript/🟦️.ts"]: "export function work(value: number): number {\n  let total = 0;\n  for (let index = 0; index < value; index += 1) total += index * 2;\n  return total;\n}\n" },
  implementationGo: { [P + "🐹️go/go.mod"]: "module demo\n\ngo 1.22\n", [P + "🐹️go/🐹️.go"]: "package demo\n\nfunc Work(value int) int {\n\ttotal := 0\n\tfor i := 0; i < value; i++ {\n\t\ttotal += i * 2\n\t}\n\treturn total\n}\n" },
  implementationPython: { [P + "🐍️python/pyproject.toml"]: '[project]\nname = "demo"\n\n[tool.semio]\nrole = "library"\n', [P + "🐍️python/🐍️.py"]: "def work(value):\n    total = 0\n    for index in range(value):\n        total += index * 2\n    return total\n" },
  nestedUnit: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "🦀️rust/unit/Cargo.toml"]: rustMarker("library", "demo-unit"), [P + "🦀️rust/unit/🦀️.rs"]: "pub fn work(value: u32) -> u32 {\n    let mut total = 0;\n    for index in 0..value { total += index * 2; }\n    total\n}\n" },
  twoOwners: { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha"), [P + "../../🔩️beta/📦️packages/🟦️typescript/package.json"]: nodeMarker("tool", "demo-beta") },
  fallbackId: { [P + "🦀️rust/Cargo.toml"]: '[package]\nname = "demo-fallback"\n\n[package.metadata.semio]\nrole = "library"\n' },
  vitestConfiguration: { [P + "🟦️typescript/package.json"]: nodeMarker("framework", "demo-ts"), [P + "🟦️typescript/vitest.config.ts"]: 'import { defineConfig } from "vitest/config";\nexport default defineConfig({ test: { include: ["**/*.test.ts"] } });\n' },
};
const binary = { undecodable: { path: P + "🦀️rust/🦀️.rs", bytes: [255, 216, 255, 128, 255] } };
const taxonomy = loadTaxonomy();
const out = process.argv[2];
const byte = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b));
const result = {};
const run = (name, files, bins) => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "scan-")));
  try {
    for (const [rel, text] of Object.entries(files)) { mkdirSync(dirname(join(root, rel)), { recursive: true }); writeFileSync(join(root, rel), text); }
    for (const b of bins) { mkdirSync(dirname(join(root, b.path)), { recursive: true }); writeFileSync(join(root, b.path), Buffer.from(b.bytes)); }
    const packages = discoverPackages(root, taxonomy).map(({ ownerRel, lang, target, packageRel, manifestPath, role, id, area }) => ({ ownerRel, lang, target: target ?? null, packageRel, manifestPath, role, id, area }));
    const problems = discoverPackageProblems(root, taxonomy);
    problems.sort((a, b) => byte(`${a.path}\0${a.kind}\0${a.message}`, `${b.path}\0${b.kind}\0${b.message}`));
    result[name] = { files, binary: bins, packages, problems };
  } finally { rmSync(root, { recursive: true, force: true }); }
};
for (const [name, files] of Object.entries(cases)) run(name, { ...files }, []);
for (const [name, b] of Object.entries(binary)) run(name, { [P + "🦀️rust/Cargo.toml"]: rustMarker("library", "demo-alpha") }, [b]);
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, JSON.stringify({ cases: result }, null, 1) + "\n");
const kinds = new Set();
for (const [k, v] of Object.entries(result)) { v.problems.forEach((p) => kinds.add(p.kind)); console.error(k, v.packages.length, v.problems.map((p) => p.kind).join(",")); }
console.error([...kinds].sort().join(" "));
