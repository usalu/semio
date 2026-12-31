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
const radius = 0.48;
for (const [id, anchor] of Object.entries(anchors)) {
  const { asset } = json(root + "/🗂️catalog/🏠️houses/" + id);
  const [x, y, z] = anchor.position;
  const storey = asset.building.storeys.find(s => s.id === anchor.storey);
  assert.equal(storey.floorLevelM, y, id);
  const room = storey.layout.rooms.find(r => r.id === anchor.room);
  const ring = room.outline.map(point);
  assert(inside(point([x,z]), ring) && boundaryDistance(point([x,z]), ring) >= radius, id);
  assert(Math.abs(Math.hypot(...anchor.heading) - 1) < 1e-8, id);
  for (const scale of [50, 100]) {
    const { bones } = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
    const scene = sceneOf(worldSolids(asset, bones, scale, "body"));
    let minimum = Infinity;
    for (let i = -10; i <= 10; i++) for (let j = -10; j <= 10; j++) {
      if (i*i + j*j > 100) continue;
      const u = x + radius * i / 10, v = z + radius * j / 10;
      const spans = scene.spans([u, y - 0.1, v], [u, y + 4, v]);
      const at = [id, scale, u, v].join(" ");
      assert(spans.some(s => s.solid.id === anchor.support && Math.abs(s.to - 0.1) < 1e-6), "support " + at);
      assert(spans.some(s => s.solid.id === anchor.cover && s.from >= 2.2), "cover " + at);
      for (const s of spans) if (s.to > 0.100001) minimum = Math.min(minimum, s.from - 0.1);
    }
    assert(minimum >= 2.1, id);
    console.log(id, scale, minimum.toFixed(3));
  }
}
