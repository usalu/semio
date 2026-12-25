/** 🛫️ Reads every remodel crate of a tree with the source reader and the boundary of the release build: refuses what the component build would refuse, in seconds. Usage: bun 📜️crate-preflight.ts <tree> [folder…]; exits 1 on a refusal. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative } from "node:path";
const [tree, ...given] = process.argv.slice(2) as [string, ...string[]];
const library = `${homedir()}/.rb/pg/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts`;
const source = `${homedir()}/.rb/pg/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts`;
const { limitsReadCrateV1, limitsCfgSetsV1, limitsMeasureCrateV1, limitsOverV1 } = await import(library);
const { readRustSourceClosureV1 } = await import(source);
const folders = given.length ? given : ["✏️s/🔌️plugins/📸️remodel", "🌎️hub/🧩️compositions/📸️remodel", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store", "🧰️framework/🔨️modules/⏯️tool-run"];
const manifests: string[] = [];
const walk = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!["node_modules", "target", "🗑️generated", "🖥️host"].includes(entry.name)) walk(join(folder, entry.name)); }
    else if (entry.name === "Cargo.toml") manifests.push(relative(tree, join(folder, entry.name)));
  }
};
for (const folder of folders) if (existsSync(join(tree, folder))) walk(join(tree, folder));
let refused = 0, crates = 0;
for (const manifest of manifests) {
  const crate = limitsReadCrateV1(tree, manifest);
  if (!crate) continue;
  crates += 1;
  const wasm = limitsCfgSetsV1(crate.features).find((set: { name: string }) => set.name === "wasm32");
  for (const entry of crate.entries.filter((row: { kind: string }) => row.kind === "lib")) {
    const read = async (path: string): Promise<Uint8Array | null> => { try { return readFileSync(path); } catch { return null; } };
    try { await readRustSourceClosureV1([entry.path], tree, wasm.cfg, read); }
    catch (error) { refused += 1; console.log(`REFUSED ${crate.name}: ${String((error as Error).message).slice(0, 400)}`); }
  }
  const closure = await limitsMeasureCrateV1(tree, crate, { kinds: ["lib"] });
  const over = closure ? limitsOverV1(crate, closure) : [];
  if (over.length) { refused += 1; console.log(`OVER ${crate.name}: ${over.join(", ")}; ${closure.physical.files.value} files, ${closure.physical.bytes.value} bytes, ${closure.lines} active lines`); }
}
console.log(`${crates} crates read, ${refused} refusals`);
process.exit(refused ? 1 : 0);
