import { limitsReadCrateV1, limitsCfgSetsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { resolve, dirname } from "node:path";
const root = process.cwd();
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance";
for (const part of ["", "/🪢️members"]) {
  const manifest = base + part + "/📦️packages/🦀️rust/Cargo.toml";
  const crate = limitsReadCrateV1(root, manifest)!;
  const entry = crate.entries.find(entry => entry.kind === "lib")!;
  for (const set of limitsCfgSetsV1(["artifact-app-testing"], "darwin", "arm64").filter(set => set.name === "host" || set.name === "wasm32")) {
    const inputs = await readRustSourceClosureV1([entry.path], root, [...set.cfg, "test"], async path => { const f = Bun.file(path); return await f.exists() ? new Uint8Array(await f.arrayBuffer()) : null; }, { manifestDirectory: resolve(root, dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined });
    const bytes = inputs.reduce((sum, item) => sum + item.bytes, 0);
    console.log(JSON.stringify({ crate: crate.name, cfg: set.name, bytes, limit: 262144, files: inputs.length, active: inputs.reduce((sum, item) => sum + item.activeLines, 0), addressTest: inputs.some(item => item.path.includes("🔀️addresses/🦀️.rs")), fixture: inputs.some(item => item.path.endsWith("📐️description/🧪️tests/🧫️fixtures/🔣️.json")) }));
  }
}
