import { readFileSync } from "node:fs";
import { modelOfAsset, qualityOf, resolveScenes } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts";
import { withHouseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

const catalog = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/";
const scales = [50, 100, 200, 500];
const progress = { report: () => undefined, cancelled: () => false };
for (const [id] of fixture.sites) {
  const { asset } = JSON.parse(readFileSync(catalog + id + "/🔣️.json", "utf8"));
  const winter = withHouseContext(asset, 1, "snow", "snow", undefined, 0.12);
  for (const scale of scales) {
    const doc = await modelOfAsset(winter, { style: "realistic", poses: [winter.presentation.defaultPose], clips: [], modes: ["body"], scales: [scale] });
    await resolveScenes(doc, (requested) => qualityOf(winter, requested), progress);
    console.log(id, scale, winter.volumes[scale].body.length);
  }
}
