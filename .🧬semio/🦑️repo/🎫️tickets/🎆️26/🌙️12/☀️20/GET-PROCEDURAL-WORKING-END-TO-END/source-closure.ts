/** 📐️ Counts the Rust library closure of single crates with the admission functions: `source-closure.ts <target|-> <feature,…|-> <lib.rs>…`, one `--files` flag lists every file.
 * @see ./source-limits.ts */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { mergeCargoCfgFeaturesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";

const list = process.argv.includes("--files");
const [target, features, ...manifests] = process.argv.slice(2).filter((each) => each !== "--files") as [string, string, ...string[]];
const root = process.cwd(), analysis = createRustSourceAnalysisV1(4194304);
const cfg = execFileSync("rustc", ["--print", "cfg", ...(target === "-" ? [] : ["--target", target])], { encoding: "utf8" }).trim().split("\n");
for (const folder of manifests) {
  const manifest = readFileSync(resolve(folder, "Cargo.toml"), "utf8"), path = /\[lib\][^[]*?path\s*=\s*"([^"]+)"/.exec(manifest)?.[1] ?? "src/lib.rs";
  const entry = resolve(folder, path).slice(root.length + 1), read: string[] = [];
  const inputs = await readRustSourceClosureV1([entry], root, mergeCargoCfgFeaturesV1(cfg, features === "-" ? [] : features.split(",")), async (at: string) => { const full = resolve(root, at); if (!existsSync(full)) return null; const bytes = readFileSync(full); read.push(`    ${bytes.length} ${at}`); return bytes; }, { manifestDirectory: dirname(resolve(folder, "Cargo.toml")) }, analysis, false);
  const { lines, bytes, files } = rustSourceCountsV1(inputs);
  console.log(`${folder}: lines ${lines}/4000, bytes ${bytes}/262144, files ${files}/32`);
  if (list) for (const each of inputs as unknown as { activeLines: number; bytes: number; kind: string; path?: string }[]) if (each.kind !== "embedded") console.log(`    ${each.activeLines} lines ${each.bytes} bytes ${each.path ?? ""}`);
}
