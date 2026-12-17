import { ok } from "node:assert";
import { join } from "node:path";

const modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const { limitsReadCrateV1, limitsMeasureCrateV1 } = await import(join(process.cwd(), modules, "📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const terminals = ["🎛️dashboard/🖥️terminal", "🎛️dashboard/🖥️terminal/🧱️core", "🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws"];
for (const root of [process.cwd(), ...process.argv.slice(2)]) {
  for (const terminal of terminals) {
    const crate = limitsReadCrateV1(root, join(modules, terminal, "📦️packages/🦀️rust/Cargo.toml"));
    ok(crate);
    for (const [phase, kinds] of [["production", ["lib", "bin", "build"]], ["tests", ["lib-test", "test"]]] as const) {
      const result = await limitsMeasureCrateV1(root, crate, { kinds });
      if (!result) continue;
      const { lines, physical, set, entry } = result;
      const files = physical.files.value, bytes = physical.bytes.value;
      const { maxActiveLines, maxSourceBytes, maxSourceFiles } = crate.boundary;
      console.log(JSON.stringify({ root, crate: crate.name, phase, lines, bytes, files, set, entry, maxActiveLines, maxSourceBytes, maxSourceFiles }));
      ok(lines <= maxActiveLines && bytes <= maxSourceBytes && files <= maxSourceFiles, JSON.stringify({ root, crate: crate.name, phase, lines, bytes, files }));
    }
  }
}
