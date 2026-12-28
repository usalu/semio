/** 📏️ Counts every draw crate as it is after all prepared edits (`check-all-plans.py --state`) with the build's own counter
 * for the wasm component cfg, and lists those above 85 % of a budget with their largest files.
 * Usage from the repository root: repo <this file>. Writes nothing. */
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
const tree = process.cwd();
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(tree, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const checker = Bun.spawnSync(["python3", "-I", "-B", join(import.meta.dir, "check-all-plans.py"), "--state"], { cwd: import.meta.dir, maxBuffer: 1 << 29 });
if (checker.exitCode !== 0) throw new Error(checker.stderr.toString());
const output = checker.stdout.toString();
const state = JSON.parse(output.slice(output.indexOf('{"files"'))) as { files: Record<string, string>; deleted: string[]; moved: [string, string][] };
const gone = new Set(state.deleted);
const disk = (path: string): Uint8Array | null => { try { return statSync(path).isFile() ? readFileSync(path) : null; } catch { return null; } };
const read = async (path: string): Promise<Uint8Array | null> => {
  const rel = relative(tree, path);
  if (gone.has(rel)) return null;
  if (rel in state.files) return Buffer.from(state.files[rel]!, "utf8");
  const found = disk(path);
  if (found) return found;
  for (const [source, target] of state.moved) if (rel === target || rel.startsWith(target + "/")) return disk(join(tree, source + rel.slice(target.length)));
  return null;
};
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_pointer_width="32"', 'target_endian="little"', 'panic="abort"'];
const owners = ["✏️s/🔌️plugins/🖍️draw/", "🌎️hub/🧩️compositions/🖍️draw/", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/"];
const manifests = new Set(owners.filter(owner => existsSync(join(tree, owner))).flatMap(owner => [...new Bun.Glob("**/Cargo.toml").scanSync({ cwd: join(tree, owner) })].map(path => owner + path)));
for (const rel of Object.keys(state.files)) if (rel.endsWith("/Cargo.toml") && owners.some(owner => rel.startsWith(owner))) manifests.add(rel);
type Row = { name: string; share: number; text: string; files: string[] };
const rows: Row[] = [], failed: string[] = [];
for (const manifest of manifests) {
  if (manifest.includes("node_modules") || manifest.includes("🧪️tests") || manifest.includes("🔮️oracles") || gone.has(manifest)) continue;
  const parsed = Bun.TOML.parse(new TextDecoder().decode((await read(join(tree, manifest)))!)) as any;
  if (!parsed.package) continue;
  const entry = join(tree, dirname(manifest), parsed.lib?.path ?? "src/lib.rs");
  if (!await read(entry)) continue;
  const declared = parsed.package.metadata?.semio ?? {};
  const limits = { bytes: declared.maxSourceBytes ?? 262144, files: declared.maxSourceFiles ?? 32, lines: declared.maxActiveLines ?? 4000 };
  try {
    const inputs = await readRustSourceClosureV1([entry], tree, cfg, read, undefined, undefined, false);
    const counts = rustSourceCountsV1(inputs);
    const share = Math.max(counts.bytes / limits.bytes, counts.files / limits.files, counts.lines / limits.lines);
    const files = inputs.filter((input: any) => input.kind !== "embedded").sort((a: any, b: any) => b.bytes - a.bytes).slice(0, 8).map((input: any) => `    ${input.bytes}\t${input.activeLines}\t${input.path.split("/🔖️1/🪆️subsets/").pop()}`);
    rows.push({ name: parsed.package.name, share, text: `${parsed.package.name}: bytes ${counts.bytes}, files ${counts.files}, lines ${counts.lines}`, files });
  } catch (error) {
    failed.push(`${parsed.package.name}: ${String((error as Error).message).slice(0, 240)}`);
  }
}
for (const row of rows.filter(row => row.share >= 0.85).sort((a, b) => b.share - a.share)) console.log(`${row.share > 1 ? "OVER" : "near"} ${Math.round(row.share * 100)}% ${row.text}\n${row.files.join("\n")}`);
for (const row of rows.filter(row => /drawing-(geometry|scene)(-base|-tools|-core)?$/.test(row.name))) console.log(`of ${Math.round(row.share * 100)}% ${row.text}`);
for (const line of failed) console.log(`UNREAD ${line}`);
console.log(`${rows.length} crates counted, ${rows.filter(row => row.share > 1).length} over, ${rows.filter(row => row.share >= 0.85).length} at 85 % or more, ${failed.length} unread`);
