/** 📈️ Prints the root of a clip at its key times with the second differences ahead and upward in millimetres, to see ripples from key to key: `bun keysx.ts <asset json> <clip>`. */
import { readFileSync } from "node:fs";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";

if (import.meta.main) {
  const asset = (JSON.parse(readFileSync(process.argv[2]!, "utf8")) as AssetDocument).asset;
  const clip = asset.clips.find((candidate) => candidate.id === process.argv[3])!;
  const times = clip.keys.map((key) => key.t), step = times[1]! - times[0]!;
  const at = times.map((t) => [-1, 0, 1].map((k) => sampleClip(asset, clip, t + k * step).root));
  console.log(at.map((r, i) => `${times[i]!.toFixed(3)} x ${(r[1]!.x * 1000).toFixed(2)} ${((r[0]!.x - 2 * r[1]!.x + r[2]!.x) * 1000).toFixed(2)} y ${(r[1]!.y * 1000).toFixed(2)} ${((r[0]!.y - 2 * r[1]!.y + r[2]!.y) * 1000).toFixed(2)} [${sampleClip(asset, clip, times[i]!).contacts.join(" ")}]`).join("\n"));
}
