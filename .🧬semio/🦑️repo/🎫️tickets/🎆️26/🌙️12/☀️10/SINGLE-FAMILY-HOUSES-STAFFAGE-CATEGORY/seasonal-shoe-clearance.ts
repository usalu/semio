import { readFileSync } from "node:fs";
import { Box3, Ray, Vector3 } from "three";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { withHouseContext, type OutdoorActivity } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

const selected: readonly (readonly [number, OutdoorActivity])[] = [[1,"walk"],[4,"garden"],[7,"play"],[10,"harvest"]];
const scale = 50;
const levels = [];
const direction = new Vector3(0,-1,0);
for (const [id] of fixture.sites) {
  const { asset } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🔣️.json", "utf8"));
  for (const [month, pose] of selected) {
    const model = withHouseContext(asset, month, pose);
    const volume = model.volumes[scale];
    const body = volume.body.filter((s) => !s.id.startsWith("garden-"));
    const variant = { ...model, volumes: { ...model.volumes, [scale]: { ...volume, body } } };
    const state = evaluate(variant, { kind: "pose", pose: model.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
    const posed = worldSolids(variant, state.bones, scale, "body");
    const floors = posed.filter((s) => !s.id.startsWith("visitor-")).map((s) => ({...s, bounds: new Box3().setFromArray(s.positions)}));
    const shoes = posed.filter((s) => s.id.startsWith("visitor-shoe-"));
    if (shoes.length !== 2) throw Error(id + "/" + pose + " missing a shoe");
    for (const shoe of shoes) {
      const box = new Box3().setFromArray(shoe.positions);
      const center = box.getCenter(new Vector3());
      const ray = new Ray(new Vector3(center.x, box.min.y + 0.3, center.z), direction);
      let surfaceY = -Infinity;
      let surface = "";
      const [a,b,c,hit] = Array.from({length:4},()=>new Vector3());
      for (const solid of floors) {
        if (!ray.intersectsBox(solid.bounds)) continue;
        for (let i=0;i<solid.indices.length;i+=3) {
          a.fromArray(solid.positions,3*solid.indices[i]);
          b.fromArray(solid.positions,3*solid.indices[i+1]);
          c.fromArray(solid.positions,3*solid.indices[i+2]);
          const p = ray.intersectTriangle(a,b,c,false,hit);
          if (p && p.y>surfaceY) { surfaceY = p.y; surface = solid.id; }
        }
      }
      const distance = box.min.y - surfaceY;
      if (!Number.isFinite(distance) || Math.abs(distance)>0.035) throw Error(JSON.stringify({id,pose,shoe:shoe.id,surface,center:center.toArray(),distance}));
      levels.push({id,pose,shoe:shoe.id,surface,distance});
    }
  }
}
console.log("checked footprints",levels.length);
console.log("maximum absolute distance",Math.max(...levels.map(x=>Math.abs(x.distance))).toFixed(6));
console.log(JSON.stringify([...new Set(levels.map(x=>x.surface))].sort()));
