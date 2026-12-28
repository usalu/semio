/** 📐️ Prints the source-boundary counts of every draw crate with the admission's own closure reader, for the wasm guest cfg. */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const draw = join(root, "✏️s/🔌️plugins/🖍️draw");
const limits = { bytes: 262144, files: 32, lines: 4000 };
const manifests = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry =>
  entry.isDirectory() ? manifests(join(directory, entry.name)) : entry.name === "Cargo.toml" ? [join(directory, entry.name)] : []);
const read = async (path: string): Promise<Uint8Array | null> => { try { return statSync(path).isFile() ? readFileSync(path) : null; } catch { return null; } };
const rows: { name: string; share: number; counts: { bytes: number; files: number; lines: number }; files: string[] }[] = [];
for (const manifest of manifests(draw)) {
  const toml = Bun.TOML.parse(readFileSync(manifest, "utf8")) as { package?: { name: string }; lib?: { path?: string }; features?: Record<string, unknown> };
  if (!toml.package || !toml.lib?.path) continue;
  const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_pointer_width="32"', 'panic="abort"', ...Object.keys(toml.features ?? {}).map(name => `feature="${name}"`)];
  try {
    const inputs = await readRustSourceClosureV1([resolve(dirname(manifest), toml.lib.path)], root, cfg, read, undefined, undefined, false);
    const counts = rustSourceCountsV1(inputs);
    rows.push({ name: toml.package.name, counts, share: Math.max(counts.bytes / limits.bytes, counts.files / limits.files, counts.lines / limits.lines), files: inputs.filter(input => input.kind !== "embedded").map(input => `  ${input.bytes}\t${input.activeLines}\t${relative(draw, resolve(root, input.path))}`) });
  } catch (error) {
    console.log(`${toml.package.name}: not counted: ${String(error).slice(0, 300)}`);
  }
}
rows.sort((a, b) => b.share - a.share);
console.log(`limits bytes ${limits.bytes}, files ${limits.files}, active lines ${limits.lines}; ${rows.length} crates`);
for (const row of rows.filter(row => /drawing-(model|notices|shapes|paint)$/.test(row.name))) console.log(`\n== ${row.name}: ${row.counts.bytes} bytes, ${row.counts.files} files, ${row.counts.lines} active lines (${Math.round(row.share * 100)}%)\n  bytes\tlines\tfile under 🖍️draw\n${row.files.join("\n")}`);
