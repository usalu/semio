/** 🎭️ styles.ts <asset…>: every rendition of a plant through the season transform and the evaluation, every stage at every scale the rendition has, without drawing; prints what is refused.
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts — seasonedRendition
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { seasonedAsset, seasonedRendition } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { STAFFAGE } from "../kit/🟦️.ts";

const read = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
for (const id of process.argv.slice(2)) {
  const folder = join(STAFFAGE, "🗂️catalog/🌳️vegetation", id);
  const asset = read(join(folder, "🔣️.json")).asset;
  const season = read(join(folder, "🍂️season/🔣️.json")).season;
  const refused: string[] = [];
  let drawn = 0;
  for (const style of ["aquarell", "futuristic", "goofy", "manga", "retro"]) {
    const file = join(folder, "🎭️styles", style, "🔣️.json");
    if (!existsSync(file)) continue;
    const rendition = read(file).rendition;
    const entry = read(join(STAFFAGE, "🗂️catalog/🎭️styles", style, "🔣️.json")).style;
    for (const scale of Object.keys(rendition.representations)) for (const stage of season.stages) {
      try {
        const state = { stage: stage.stage, progress: 0.5, snow: 0, drought: 0, frost: 0 };
        const made = seasonedAsset(asset, season, state);
        evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } } as never, { style: entry, rendition: seasonedRendition(rendition, asset, season, state) } as never);
        drawn++;
      } catch (error) { refused.push(`${style} 1:${scale} ${stage.stage}: ${(error as Error).message.slice(0, 260)}`); }
    }
  }
  console.log(id, drawn, "evaluated,", refused.length, "refused");
  for (const line of [...new Set(refused.map((r) => r.replace(/ \S+: /u, " *: ")))].slice(0, 12)) console.log(" ", line);
}
