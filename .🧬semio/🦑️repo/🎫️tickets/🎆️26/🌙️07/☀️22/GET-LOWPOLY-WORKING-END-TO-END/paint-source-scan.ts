import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const source = join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(pathToFileURL(source).href);
const paint = join(root, "🧰️framework/🔨️modules/🗺️surface/🎨️paint");
const entries = [
  ["paint", join(paint, "🦀️.rs")],
  ["model", join(paint, "🧬️model", "🦀️.rs")],
] as const;

for (const [name, entry] of entries) {
  const files = await readRustSourceClosureV1(
    [entry], root, ["target_arch=wasm32", "target_os=unknown", "target_env="],
    (path: string) => readFile(path).catch(() => null), undefined, undefined, false,
  );
  console.log(name, JSON.stringify(rustSourceCountsV1(files)));
  for (const file of files) console.log(file.activeLines, file.path);
}
