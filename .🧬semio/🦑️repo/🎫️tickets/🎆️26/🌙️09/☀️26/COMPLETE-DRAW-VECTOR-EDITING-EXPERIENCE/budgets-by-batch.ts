/** 📏️ Counts crates against their source budgets in the present tree and after each batch (the states of `batch-states.py`), with the build's own counter for the wasm component and macOS host cfgs.
 * Usage from the repository root: repo <this file> <folder of states> <step> [step ...]. Writes `<folder>/<step>.counts.json`; reads the tree only. */
import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
const tree = process.cwd();
const [folder, ...steps] = process.argv.slice(2);
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(tree, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_pointer_width="32"', 'target_endian="little"', 'panic="abort"'];
const host = ['target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"', 'unix', 'target_pointer_width="64"', 'target_endian="little"', 'panic="unwind"'];
const owners = ["🧰️framework/", "✏️s/🔌️plugins/🖍️draw/", "🌎️hub/", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/"];
const present = owners.filter(owner => existsSync(join(tree, owner))).flatMap(owner => [...new Bun.Glob("**/Cargo.toml").scanSync({ cwd: join(tree, owner) })].map(path => owner + path));
for (const step of steps) {
  const state = JSON.parse(readFileSync(join(folder!, `${step}.json`), "utf8")) as { files: Record<string, string>; deleted: string[]; moved: [string, string][] };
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
  const manifests = new Set([...present, ...Object.keys(state.files).filter(rel => rel.endsWith("/Cargo.toml"))]);
  const rows: Record<string, { bytes: number; files: number; lines: number; share: number; manifest: string; largest: string[] }> = {}, unread: Record<string, string> = {};
  for (const manifest of manifests) {
    if (manifest.includes("node_modules") || manifest.includes("🧪️tests") || manifest.includes("🔮️oracles") || gone.has(manifest)) continue;
    const text = await read(join(tree, manifest));
    if (!text) continue;
    const parsed = Bun.TOML.parse(new TextDecoder().decode(text)) as any;
    if (!parsed.package) continue;
    const entry = join(tree, dirname(manifest), parsed.lib?.path ?? "src/lib.rs");
    if (!await read(entry)) continue;
    const declared = parsed.package.metadata?.semio?.["rust-source-boundary"] ?? parsed.package.metadata?.semio ?? {};
    const limits = { bytes: declared.maxSourceBytes ?? 262144, files: declared.maxSourceFiles ?? 32, lines: declared.maxActiveLines ?? 4000 };
    try {
      const features = Object.keys(parsed.features ?? {}).filter(feature => !/test/i.test(feature)).map(feature => `feature="${feature}"`);
      const closures = [await readRustSourceClosureV1([entry], tree, [...cfg, ...features], read), await readRustSourceClosureV1([entry], tree, [...host, ...features], read)];
      const [wasm, native] = closures.map(rustSourceCountsV1) as any[];
      const counts = { bytes: Math.max(wasm.bytes, native.bytes), files: Math.max(wasm.files, native.files), lines: Math.max(wasm.lines, native.lines) };
      const share = Math.max(counts.bytes / limits.bytes, counts.files / limits.files, counts.lines / limits.lines);
      const largest = share < 0.9 ? [] : (closures[0] as any[]).filter(input => input.kind !== "embedded").sort((a, b) => b.bytes - a.bytes).slice(0, 4).map(input => `${input.bytes} B ${input.activeLines} lines ${relative(tree, input.path)}`);
      rows[parsed.package.name] = { ...counts, share, manifest, largest };
    } catch (error) {
      unread[parsed.package.name] = String((error as Error).message).slice(0, 300);
    }
  }
  writeFileSync(join(folder!, `${step}.counts.json`), JSON.stringify({ rows, unread }));
  console.log(`${step}: ${Object.keys(rows).length} counted, ${Object.values(rows).filter(row => row.share > 1).length} over, ${Object.keys(unread).length} unread`);
}
