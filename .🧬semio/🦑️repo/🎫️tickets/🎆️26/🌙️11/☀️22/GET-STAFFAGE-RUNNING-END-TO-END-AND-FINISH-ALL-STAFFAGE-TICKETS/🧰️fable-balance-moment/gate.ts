/** 🚦️ The check of an asset as the check CLI runs it with `--moments gate`, on the catalog file, another file, or in memory with the structural dynamics overridden: `bun gate.ts [--samples 9] [--dynamics inertial|quasi-static] [--file <asset json>] [--no-moments] <asset id>…` prints `✓ <id>` or the problems.
 *
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts — `checkAsset` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { checkAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";

if (import.meta.main) {
  const { values, positionals } = parseArgs({ allowPositionals: true, options: { samples: { type: "string", default: "9" }, dynamics: { type: "string" }, file: { type: "string" }, "no-moments": { type: "boolean", default: false }, max: { type: "string", default: "12" } } });
  const paths = values.file ? [values.file] : (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).filter((entry) => positionals.includes(entry.folder)).map((entry) => entry.path);
  for (const path of paths) {
    const read = (JSON.parse(readFileSync(path, "utf8")) as AssetDocument).asset;
    const asset: Asset = values.dynamics ? { ...read, structure: { ...read.structure, dynamics: values.dynamics as "inertial" } } : read;
    const problems = checkAsset(asset, Number(values.samples), values["no-moments"] ? {} : { moments: "gate" });
    console.log(`${problems.length ? "✗" : "✓"} ${asset.id}${problems.length ? ` ${problems.length} problem(s)` : ""}`);
    for (const problem of problems.slice(0, Number(values.max))) console.log(`  ${problem.slice(0, 260)}`);
  }
}
