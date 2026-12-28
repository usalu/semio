/** 📏️ Counts every framework and draw crate's whole Rust source closure with the build's own counter, under the repository limits' cfg sets (host, wasm component, browser).
 * Usage: repo <this file> [tree root]. Exits 1 when a crate is over a budget. */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const tree = resolve(process.argv[2] ?? process.cwd());
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const { limitsCfgSetsV1 } = await import(join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const manifests = ["🧰️framework", "✏️s/🔌️plugins/🖍️draw", "🌎️hub/🧩️compositions/🖍️draw", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw"].filter(owner => existsSync(join(tree, owner))).flatMap(owner => [...new Bun.Glob("**/Cargo.toml").scanSync({ cwd: join(tree, owner) })].map(path => join(owner, path)));
const rows: { name: string; share: number; text: string }[] = [], failed: string[] = [];
for (const manifest of manifests) {
  if (manifest.includes("node_modules") || manifest.includes("🧪️tests") || manifest.includes("🔮️oracles")) continue;
  const parsed = Bun.TOML.parse(readFileSync(join(tree, manifest), "utf8")) as any;
  if (!parsed.package) continue;
  const entry = join(tree, dirname(manifest), parsed.lib?.path ?? "src/lib.rs");
  if (!existsSync(entry)) continue;
  const declared = parsed.package.metadata?.semio?.["rust-source-boundary"] ?? {};
  const limits = { bytes: declared.maxSourceBytes ?? 262144, files: declared.maxSourceFiles ?? 32, lines: declared.maxActiveLines ?? 4000 };
  try {
    const features = Object.keys(parsed.features ?? {}).filter(feature => !/test/i.test(feature));
    const measured = await Promise.all((limitsCfgSetsV1(features) as { cfg: string[] }[]).map(async set => rustSourceCountsV1(await readRustSourceClosureV1([entry], tree, set.cfg, async (path: string) => existsSync(path) ? readFileSync(path) : null))));
    const counts = { bytes: Math.max(...measured.map(one => one.bytes)), files: Math.max(...measured.map(one => one.files)), lines: Math.max(...measured.map(one => one.lines)) };
    const share = Math.max(counts.bytes / limits.bytes, counts.files / limits.files, counts.lines / limits.lines);
    rows.push({ name: parsed.package.name, share, text: `${parsed.package.name}: bytes ${counts.bytes}/${limits.bytes}, files ${counts.files}/${limits.files}, lines ${counts.lines}/${limits.lines}` });
  } catch (error) {
    failed.push(`${parsed.package.name}: ${String((error as Error).message).slice(0, 200)}`);
  }
}
for (const row of rows.filter(row => row.share >= 0.9).sort((a, b) => b.share - a.share)) console.log(`${row.share > 1 ? "OVER" : "near"} ${Math.round(row.share * 100)}% ${row.text}`);
for (const line of failed) console.log(`UNREAD ${line}`);
console.log(`${rows.length} crates counted, ${rows.filter(row => row.share > 1).length} over, ${failed.length} unread`);
process.exit(rows.some(row => row.share > 1) ? 1 : 0);
