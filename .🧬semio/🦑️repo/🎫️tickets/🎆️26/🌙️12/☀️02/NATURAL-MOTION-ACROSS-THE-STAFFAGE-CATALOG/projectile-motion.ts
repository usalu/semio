/** ⚽️ Compares unpowered ball flights with gravity and keeps impact intervals separate. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";
import type { Asset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const folder = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const entries = [
  ["volleyball", "bounce", "lift", [[0,.4516],[.4636,1.1805],[1.1925,1.597]]],
  ["beach-volleyball", "bounce", "lift", [[0,.4516],[.4816,.7945],[.8245,.922]]],
  ["used-football-goal", "shot-on-crossbar", "ball", [[.02,.24],[.25,.72],[.74,1.15]]],
] as const;
const manifest = JSON.parse(readFileSync(join(folder, "🔣️.json"), "utf8"));
for (const [id, clip, bone, phases] of entries) {
  const category = manifest.entries.find((entry: { id: string }) => entry.id === id).category;
  const dir = manifest.categories.find((entry: { id: string }) => entry.id === category).folder;
  const asset = JSON.parse(readFileSync(join(folder, dir, id, "🔣️.json"), "utf8")).asset as Asset;
  const at = (timeS: number) => {
    const { x, y, z } = evaluateDrawing(asset, { kind: "clip", clip, timeS }).bones[bone]!.frame.o;
    return new Vector3(x, y, z);
  };
  for (const [a, b] of phases) {
    const start = at(a), end = at(b), duration = b - a;
    let vertical = 0, horizontal = 0;
    for (let i = 1; i < 80; i++) {
      const dt = i / 80 * duration;
      const expected = start.clone().lerp(end, dt / duration).addScaledVector(new Vector3(0, 9.80665 / 2, 0), dt * (duration - dt));
      const actual = at(a + dt);
      vertical = Math.max(vertical, Math.abs(actual.y - expected.y));
      horizontal = Math.max(horizontal, Math.hypot(actual.x - expected.x, actual.z - expected.z));
    }
    console.log(id, a, b, "vertical mm", (vertical*1000).toFixed(2), "horizontal mm", (horizontal*1000).toFixed(2));
  }
}
