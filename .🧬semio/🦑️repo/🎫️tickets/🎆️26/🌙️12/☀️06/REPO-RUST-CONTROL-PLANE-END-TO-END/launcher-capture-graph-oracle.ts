/** 🧪️ TypeScript oracle of the native compilation graph: plans a fixed two-crate workspace with the real Cargo and dumps what `readCargoCompilationGraphV1` makes of its metadata and unit graph.
 * Run: node --experimental-transform-types launcher-capture-graph-oracle.ts
 */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const units = await import(join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts"));
const out = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/📸️capture/🧪️tests/🧫️fixtures");
mkdirSync(out, { recursive: true });

const root = realpathSync(mkdtempSync(join(tmpdir(), "capture-graph-")));
const files: Record<string, string> = {
  "Cargo.toml": '[workspace]\nmembers = ["a", "b"]\nresolver = "2"\n',
  "a/Cargo.toml": '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2021"\nbuild = "build.rs"\n[features]\nextra = []\n',
  "a/build.rs": "fn main() {}\n",
  "a/src/lib.rs": "pub fn a() {}\n",
  "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.2.3-rc.1"\nedition = "2021"\ndescription = "d"\n[dependencies]\na = { path = "../a", features = ["extra"] }\n[dev-dependencies]\na = { path = "../a" }\n',
  "b/src/lib.rs": "pub fn b() { a::a() }\n",
  "b/src/main.rs": "fn main() { b::b() }\n",
};
for (const [name, text] of Object.entries(files)) { mkdirSync(join(root, name, ".."), { recursive: true }); writeFileSync(join(root, name), text); }
const pin = /channel\s*=\s*"([^"]+)"/u.exec(readFileSync(join(framework, "../rust-toolchain.toml"), "utf8"))?.[1];
const env = { ...process.env, RUSTC_BOOTSTRAP: "1", ...(pin ? { RUSTUP_TOOLCHAIN: pin } : {}) };
const cargo = (...args: string[]) => execFileSync("cargo", args, { cwd: root, env, encoding: "utf8", maxBuffer: 1 << 28 });
cargo("generate-lockfile", "--offline");
const stable = (text: string) => text.split(root).join("/w");
const cases: Record<string, string[]> = { test: ["test"], check: ["check", "-p", "b"], build: ["build", "--workspace"] };
const metadata = JSON.parse(stable(cargo("metadata", "--format-version=1", "--locked", "--offline")));
const vectors: Record<string, unknown> = { metadata, cases: {} };
for (const [name, args] of Object.entries(cases)) {
  const raw = JSON.parse(stable(cargo(...args, "--locked", "--offline", "--unit-graph", "-Zunstable-options")));
  (vectors.cases as Record<string, unknown>)[name] = { args, units: raw, graph: units.readCargoCompilationGraphV1(raw, metadata, "/w") };
}
rmSync(root, { recursive: true, force: true });
writeFileSync(join(out, "🕸️graph.json"), JSON.stringify(vectors, null, 1) + "\n");
console.log(Object.fromEntries(Object.entries(vectors.cases as Record<string, any>).map(([name, row]) => [name, row.graph.units.length])));
