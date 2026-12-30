/** 📏️ Active lines per file of one crate root with the admission counter: `surface-paint-measure.ts <tree> <root> <manifestDir> [target]`. */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { mergeCargoCfgFeaturesV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
const [tree, root, manifest, target = "wasm32-unknown-unknown"] = process.argv.slice(2) as string[];
const cfg = execFileSync("rustc", ["--print", "cfg", "--target", target], { encoding: "utf8" }).trim().split("\n");
const inputs = await readRustSourceClosureV1([root!], tree!, mergeCargoCfgFeaturesV1(cfg, []), async (path: string) => existsSync(resolve(tree!, path)) ? readFileSync(resolve(tree!, path)) : null, { manifestDirectory: resolve(tree!, manifest!) }, createRustSourceAnalysisV1(4194304), false);
for (const each of inputs) console.log(each.activeLines, each.bytes, each.kind, each.path);
console.log(JSON.stringify(rustSourceCountsV1(inputs)));
