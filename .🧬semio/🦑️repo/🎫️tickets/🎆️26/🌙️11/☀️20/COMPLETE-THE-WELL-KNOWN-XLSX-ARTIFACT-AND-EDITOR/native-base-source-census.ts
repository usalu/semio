import { resolve, dirname } from "node:path";
const root = process.cwd();
const { readRustSourceClosureV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const manifest = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml");
const cfg = new TextDecoder().decode(Bun.spawnSync(["rustc", "--print", "cfg"]).stdout).trim().split("\n");
const m = Bun.TOML.parse(await Bun.file(manifest).text()) as any;
let ordinary = new Map<string, {lines: number; bytes: number}>();
for (const test of [false, true]) {
  const inputs = await readRustSourceClosureV1([resolve(dirname(manifest), m.lib.path)], root, test ? [...cfg, "test"] : cfg, async (path: string) => {
    const file = Bun.file(path);
    return await file.exists() ? new Uint8Array(await file.arrayBuffer()) : null;
  }, { manifestDirectory: dirname(manifest) });
  console.log(JSON.stringify({ test, files: inputs.length, bytes: inputs.reduce((sum: number, x: any) => sum + x.bytes, 0), lines: inputs.reduce((sum: number, x: any) => sum + x.activeLines, 0) }));
  if (!test) ordinary = new Map(inputs.map((x: any) => [x.path, {lines: x.activeLines, bytes: x.bytes}]));
  else for (const x of inputs) { const previous = ordinary.get(x.path); const extra = x.activeLines - (previous?.lines ?? 0), bytes = x.bytes - (previous?.bytes ?? 0); if (extra || bytes) console.log(JSON.stringify({path: x.path, extra, bytes})); }
}
