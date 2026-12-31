import { readFileSync } from "node:fs";
import { houseScene } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseWeatherNormals } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { dailyClimate, NORMAL_WEATHER } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌍️climate/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

const catalog = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/";
const samples = [1, 5, 9, 13, 17, 21, 25, 29];
const counts = (times: number[]) => {
  const sorted = times.sort((a, b) => a - b);
  return { median: Number(sorted[Math.floor(sorted.length / 2)]!.toFixed(2)), max: Number(sorted.at(-1)!.toFixed(2)) };
};
for (const [id] of fixture.sites) {
  const { asset } = JSON.parse(readFileSync(catalog + id + "/🔣️.json", "utf8"));
  const site = getHouseSite(id)!;
  const normal = dailyClimate(houseWeatherNormals(id)!);
  const climate = { normal, actual: normal };
  const make = (month: number, day: number, snowM?: number) => houseScene(asset, site, { year: 2028, month, day, hour: 12 }, { ...NORMAL_WEATHER, snowM }, climate);
  make(7, 15);
  make(1, 15, 0.12);
  const elapsed = (month: number, depth?: number) => samples.map(day => {
    const start = performance.now();
    const result = make(month, day, depth);
    if (result === asset) throw Error(id + " did not prepare a scene");
    return performance.now() - start;
  });
  console.log(id, JSON.stringify({ summer: counts(elapsed(7)), winter: counts(elapsed(1, 0.12)) }));
}
