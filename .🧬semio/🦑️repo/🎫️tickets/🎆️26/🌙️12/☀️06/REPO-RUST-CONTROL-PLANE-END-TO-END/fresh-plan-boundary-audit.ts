import {join} from "node:path";
import {ok} from "node:assert";
import {readFile} from "node:fs/promises";

const root = process.argv[2] ?? process.cwd();
const modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const build = join(modules, "📚️library/🏗️build");
const {limitsReadCrateV1, limitsMeasureCrateV1} = await import(join(process.cwd(), build, "🚧️limits/🦀️crates/🟦️.ts"));
const manifests = [
  join(modules, "⌨️cli/📦️packages/🦀️rust/Cargo.toml"),
  join(build, "🕸️graph/🦀️rust/📦️packages/🦀️rust/Cargo.toml"),
  join(build, "🕸️graph/🏭️native-producer/📦️packages/🦀️rust/Cargo.toml"),
];
for (const manifest of manifests) {
  const crate = limitsReadCrateV1(root, manifest);
  ok(crate);
  const production = await limitsMeasureCrateV1(root, crate, {kinds: ["lib", "bin", "build"]});
  const tests = await limitsMeasureCrateV1(root, crate, {kinds: ["lib-test", "test"]});
  for (const [phase, measured] of [["production", production], ["tests", tests]] as const) {
    if (!measured) continue;
    console.log(JSON.stringify({crate: crate.name, phase, lines: measured.lines, limit: crate.boundary.maxActiveLines,
      entry: measured.entry, set: measured.set, selected: measured.files.filter(row => /(?:selected_source|fresh_direct|native_graph)\.rs$/.test(row.path))}));
  }
}

const counterPath = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {readRustSourceClosureV1, rustSourceCountsV1} = await import(join(process.cwd(), counterPath));
const {limitsCfgSetsV1} = await import(join(process.cwd(), build, "🚧️limits/🦀️crates/🟦️.ts"));
const dir = join(modules, "⌨️cli/🧭️repo-cli/🏃️script-runtime");
const read = async (path: string) => {
  try { return await readFile(path); } catch { return null; }
};
for (const name of ["selected_source.rs", "fresh_direct.rs"]) {
  const relative = join(dir, name);
  for (const test of [false, true]) {
    const cfg = limitsCfgSetsV1([])[0].cfg;
    const inputs = await readRustSourceClosureV1([join(root, relative)], root, test ? [...cfg, "test"] : cfg, read,
      {manifestDirectory: join(root, modules, "⌨️cli/📦️packages/🦀️rust"), generated: () => undefined});
    console.log(JSON.stringify({name, test, lines: rustSourceCountsV1(inputs).lines,
      source: inputs.find(input => input.path.endsWith(name))?.activeLines}));
  }
}

if (process.argv.includes("--full")) {
  const relative = join(modules, "⌨️cli/🦀️.rs");
  try {
    const inputs = await readRustSourceClosureV1([join(root, relative)], root, limitsCfgSetsV1([])[0].cfg, read,
      {manifestDirectory: join(root, modules, "⌨️cli/📦️packages/🦀️rust"), generated: () => undefined});
    console.log(JSON.stringify({cli: rustSourceCountsV1(inputs), selected: inputs.filter(row => /(?:selected_source|fresh_direct)\.rs$/.test(row.path))}));
  } catch (error) {
    console.error(String(error));
    process.exitCode = 1;
  }
}
