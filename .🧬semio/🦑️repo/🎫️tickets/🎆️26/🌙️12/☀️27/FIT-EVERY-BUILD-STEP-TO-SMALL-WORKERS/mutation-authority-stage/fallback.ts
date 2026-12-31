/** 🧮️ Counts, with the planner's own function, for how many norm and bim crates the offload planner could not follow the sources and would take
 * the whole-tree walk instead of the file list. Reads only. Usage, from the checkout root: bun fallback.ts <crates.txt of crate-folder.py> */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";

const root = process.cwd();
const paths = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload";
const { reachedFilesV1, workspaceDeriveFilesV1 } = await import(join(root, paths, "🗺️paths/🟦️.ts"));
const { OFFLOAD_POLICY_V1 } = await import(join(root, paths, "📐️policy/🟦️.ts"));
const maximum = OFFLOAD_POLICY_V1.limits.maximumInputFiles;
for (const plugin of ["📕️norm", "🏙️bim"]) {
  const tally = { crates: 0, followed: 0, fallback: 0, deriving: 0, derivingFallback: 0, largest: 0 };
  const examples: string[] = [];
  for (const line of readFileSync(process.argv[2]!, "utf8").split("\n")) {
    const [name, folder] = line.split("\t");
    if (!folder?.split("/").includes(plugin)) continue;
    const manifest = join(root, folder), library = /^path\s*=\s*"([^"]+\.rs)"/mu.exec(readFileSync(join(manifest, "Cargo.toml"), "utf8"))?.[1] ?? "src/lib.rs";
    const source = resolve(manifest, library);
    if (!existsSync(source)) continue;
    const reached: readonly string[] | undefined = reachedFilesV1(source, undefined, maximum, manifest);
    const followed = reached !== undefined && [source, ...reached].every((path) => path.startsWith(root + sep));
    const derives = workspaceDeriveFilesV1([source, ...(reached ?? [])]).length > 0;
    tally.crates++;
    tally[followed ? "followed" : "fallback"]++;
    if (derives) tally.deriving++;
    if (derives && !followed) tally.derivingFallback++;
    tally.largest = Math.max(tally.largest, reached?.length ?? 0);
    if (!followed && examples.length < 3) examples.push(name!);
  }
  console.log(plugin, JSON.stringify(tally), examples.join(" "), "limit", maximum);
}
