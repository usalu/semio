/** 👣️ How far the contact anchors of a clip travel while they are in contact: per span the largest travel along, the largest height over the ground and the largest travel sideways, in millimetres; and the travel of the root over one cycle against `advanceM`.
 *
 * `bun slide.ts [--file <asset json>] [--clip <id>] <asset id>…` */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";

if (import.meta.main) {
  const { values, positionals } = parseArgs({ allowPositionals: true, options: { file: { type: "string" }, clip: { type: "string" } } });
  const paths = values.file ? [values.file] : (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).filter((entry) => positionals.includes(entry.folder)).map((entry) => entry.path);
  for (const path of paths) {
    const asset: Asset = (JSON.parse(readFileSync(path, "utf8")) as AssetDocument).asset;
    for (const clip of asset.clips) {
      if (values.clip ? clip.id !== values.clip : clip.contacts.length === 0) continue;
      let along = 0, up = 0, side = 0;
      for (const span of clip.contacts) {
        const at = (t: number) => evaluate(asset, { kind: "clip", clip: clip.id, timeS: t }).anchors[span.anchor]!;
        const length = Math.min(span.toS, clip.durationS) - span.fromS, first = at(span.fromS + 1e-6);
        for (let k = 1; k <= 40; k++) { const now = at(span.fromS + (length * k) / 40 - 1e-6); along = Math.max(along, Math.abs(now.at.x - first.at.x)); up = Math.max(up, Math.abs(now.at.y)); side = Math.max(side, Math.abs(now.z - first.z)); }
      }
      const travel = evaluate(asset, { kind: "clip", clip: clip.id, timeS: clip.durationS }).root.x - evaluate(asset, { kind: "clip", clip: clip.id, timeS: 0 }).root.x;
      console.log(`${asset.id} ${clip.id}: contacts travel along ${(along * 1000).toFixed(2)} mm, height ${(up * 1000).toFixed(2)} mm, sideways ${(side * 1000).toFixed(2)} mm; root travel ${travel.toFixed(4)} m, advanceM ${clip.advanceM ?? "-"}`);
    }
  }
}
