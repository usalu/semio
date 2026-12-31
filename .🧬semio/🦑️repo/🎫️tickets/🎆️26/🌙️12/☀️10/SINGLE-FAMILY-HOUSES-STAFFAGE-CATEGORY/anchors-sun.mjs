import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const house = root + "/🔨️modules/🗂️catalog/🏠️house";
const folder = house + "/🌳️context/👥️staffage/📍️anchors";
const json = path => JSON.parse(readFileSync(path + "/🔣️.json", "utf8"));
const moduleAt = path => import(pathToFileURL(resolve(house, path, "🟦️.ts")).href);
const Ajv = createRequire(root + "/index.js")("ajv/dist/2020");
const validate = new Ajv().compile(json(folder + "/🧬️schema"));
const anchors = json(folder);
assert(validate(anchors), JSON.stringify(validate.errors));
assert.deepEqual(Object.keys(anchors).sort(), Object.keys(json(house + "/🌍️context")).sort());
const { evaluate } = await moduleAt("../../🧮️evaluation");
const { worldSolids } = await moduleAt("../🧊️volumes/🌓️silhouette");
const { sceneOf } = await moduleAt("🧊️model/🔦️scene");
const { point, inside, boundaryDistance } = await moduleAt("🗺️layout/📐️geometry");
const { houseSun } = await moduleAt("../../🌍️climate/☀️solar");
const sites = json(house + "/🌍️context");

for (const [id, anchor] of Object.entries(anchors)) {
  const { asset } = json(root + "/🗂️catalog/🏠️houses/" + id);
  const { bones } = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } });
  const scene = sceneOf(worldSolids(asset, bones, 50, "body"));
  const bare = [];
  for (const month of [6, 7, 8, 9]) for (const hour of [11, 12, 13, 14, 15, 16, 17]) {
    const sun = houseSun(sites[id], { year: 2028, month, day: 15, hour });
    assert.ok(sun && sun.elevation > 0);
    const target = sun.direction.map(component => component * 50);
    for (const h of [1.1, 1.65]) {
      const [x, y, z] = anchor.position;
      const origin = [x, y + h, z];
      const blockers = scene.spans(origin, target.map((value, i) => value + origin[i]))
        .filter(span => !/glaz|glass|net|wire|water/i.test(span.solid.material));
      if (blockers.length === 0) bare.push(month + "/" + hour + "/" + h);
    }
  }
  console.log(id, (56 - bare.length) + "/56 blocked", bare.join(" "));
}
