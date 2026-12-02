/** 🔁️ Verifies cycle travel in the native neutral model across the live staffage catalog. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";
import type { Asset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { modelOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { poseModel } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const generated = join(import.meta.dir, "🗑️generated");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const rows: {id: string; clip: string; advanceM: number; maximumM: number}[] = [];
const cycles = [-99, -7, -3, -2, -1, 0, 1, 2, 5, 7, 99];
let stationary = 0;
for (const { id, category } of manifest.entries) {
  const asset = read(join(catalog, folders.get(category)!, id, "🔣️.json")).asset as Asset;
  const root = asset.rig.root;
  for (const clip of asset.clips) {
    if (!clip.loop) continue;
    const origin = (timeS: number) => evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS, space: "world" }).bones[root]!.frame.o;
    const start = origin(0), end = origin(clip.durationS);
    const climbs = (clip.inPlaceVelocity?.upMS ?? 0) !== 0;
    const advance = new Vector3(end.z - start.z, climbs ? end.y - start.y : 0, end.x - start.x);
    if (advance.lengthSq() < 1e-16) {
      stationary++;
      continue;
    }
    const model = await modelOf(asset, { style: "realistic", scale: 50, view: "light-solid", poses: [], clips: [clip.id], clipSpace: "world" });
    const translation = model.animations[0]!.channels.find(({ target }) => "node" in target && target.node === root && target.path === "translation");
    if (!translation?.cycleTranslation || advance.distanceTo(new Vector3(...translation.cycleTranslation)) > 1e-8) throw Error(`${id}/${clip.id}: incorrect cycle translation`);
    let maximumM = 0;
    for (const cycle of cycles) {
      const expected = new Vector3(start.z, climbs ? start.y : 0, start.x).addScaledVector(advance, cycle);
      const timeS = clip.durationS * cycle;
      const transform = poseModel(model, { animation: clip.id, timeS }).world[root]!;
      const actual = new Vector3(transform[12], climbs ? transform[13] : 0, transform[14]);
      const native = origin(timeS);
      const nativePosition = new Vector3(native.z, climbs ? native.y : 0, native.x);
      maximumM = Math.max(maximumM, expected.distanceTo(actual), nativePosition.distanceTo(actual));
    }
    rows.push({ id, clip: clip.id, advanceM: advance.length(), maximumM });
  }
}
writeFileSync(join(generated, "loop-root-world-replay.json"), JSON.stringify({ stationary, traveling: rows }, null, 2));
const maxErrorM = Math.max(...rows.map(row => row.maximumM));
if (!Number.isFinite(maxErrorM) || maxErrorM > 1e-8) throw Error(`Largest cycle boundary difference ${maxErrorM} m`);
console.log(`${rows.length} traveling loops, ${rows.length * cycles.length} boundary probes, worst error ${maxErrorM} m; ${stationary} stationary roots`);
