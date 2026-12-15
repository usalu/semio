/** 🗺️ One line per clip of an asset: how many judged instants the moment rule refuses, by cause, in which spans of time, with the worst residual, the contact spans and the ballistic phases of the clip. `bun survey.ts --asset <id> [--file <asset json>] [--clip ids] [--samples 9] [--failing]`: `--failing` leaves out the clips without a refused instant.
 * @see ./kit.ts — `instantOf`, `judgedTimes` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { instantOf, judgedTimes } from "./kit.ts";

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, file: { type: "string" }, clip: { type: "string" }, samples: { type: "string", default: "9" }, failing: { type: "boolean", default: false } } });
  const path = values.file ?? (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const asset = (JSON.parse(readFileSync(path, "utf8")) as AssetDocument).asset;
  let total = 0;
  for (const clip of asset.clips) {
    if (values.clip && !values.clip.split(",").includes(clip.id)) continue;
    const instants = judgedTimes(clip, Number(values.samples)).map((t) => instantOf(asset, clip, t)), refused = instants.filter((instant) => instant.cause !== undefined);
    total += refused.length;
    if (values.failing && refused.length === 0) continue;
    const causes: Record<string, number> = {}, spans: [number, number][] = [];
    for (const instant of refused) causes[instant.cause!] = (causes[instant.cause!] ?? 0) + 1;
    for (const instant of instants) {
      if (instant.cause === undefined) continue;
      const before = instants[instants.indexOf(instant) - 1];
      if (before?.cause !== undefined && spans.length) spans[spans.length - 1]![1] = instant.t;
      else spans.push([instant.t, instant.t]);
    }
    console.log(`${clip.id} [${clip.durationS}s ${clip.loop ? "loop" : "once"} ${clip.rootMotion}] ${refused.length}/${instants.filter((instant) => instant.judged).length} ${Object.entries(causes).map(([cause, count]) => `${cause} ${count}`).join(" ")} worst ${Math.max(0, ...refused.map((instant) => (Number.isFinite(instant.normNm) ? instant.normNm : 9999))).toFixed(1)} | refused ${spans.map(([a, b]) => `${a.toFixed(2)}-${b.toFixed(2)}`).join(" ")} | contacts ${clip.contacts.map((span) => `${span.anchor}:${span.fromS}-${span.toS}`).join(" ")} | ballistic ${(clip.phases ?? []).filter((phase) => phase.ballistic).map((phase) => `${phase.fromS}-${phase.toS}`).join(" ") || "-"}`);
  }
  console.log(`${asset.id}: ${total} refused instant(s), supports ${asset.structure.supports?.join(",") ?? "-"}, dynamics ${asset.structure.dynamics ?? "-"}`);
}
