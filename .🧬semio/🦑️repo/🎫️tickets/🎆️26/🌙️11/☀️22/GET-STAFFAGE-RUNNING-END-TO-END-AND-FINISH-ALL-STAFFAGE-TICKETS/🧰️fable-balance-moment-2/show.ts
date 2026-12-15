/** 🔦️ Lists the instants of a clip as the moment rule sees them: verdict, residual, centre of mass, zero-moment point and the span of the loaded patches. `bun show.ts --asset <id> --clip <id> [--file <asset json>] [--all] [--samples 9]`: only the refused instants unless `--all`.
 * @see ./kit.ts — `instantOf`, `line` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { clipOf, instantOf, judgedTimes, line } from "./kit.ts";

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, clip: { type: "string" }, file: { type: "string" }, all: { type: "boolean", default: false }, samples: { type: "string", default: "9" } } });
  const path = values.file ?? (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const asset = (JSON.parse(readFileSync(path, "utf8")) as AssetDocument).asset;
  for (const id of values.clip ? values.clip.split(",") : asset.clips.map((clip) => clip.id)) {
    const clip = clipOf(asset, id), instants = judgedTimes(clip, Number(values.samples)).map((t) => instantOf(asset, clip, t));
    const refused = instants.filter((instant) => instant.cause !== undefined);
    console.log(`${asset.id} ${id}: ${refused.length} of ${instants.filter((instant) => instant.judged).length} judged instants refused (${instants.length} sampled)`);
    for (const instant of values.all ? instants : refused) console.log(`  ${line(instant)}`);
  }
}
