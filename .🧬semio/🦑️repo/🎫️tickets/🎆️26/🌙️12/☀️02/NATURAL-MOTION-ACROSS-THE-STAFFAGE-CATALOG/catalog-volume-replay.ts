/** 🧊️ Replays each staffage asset's neutral model at exported animation frame times. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Matrix4, Vector3 } from "three";
import type { Asset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { frameTimes, modelNodePoseOf, modelOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { poseModel } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const out = join(import.meta.dir, "🗑️generated");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const parts = Number(process.argv[2] ?? "1");
const part = Number(process.argv[3] ?? "0");
if (!Number.isInteger(parts) || !Number.isInteger(part) || part < 0 || part >= parts) throw Error("Expected part count and zero-based part number");
const selected = new Set(process.argv.slice(4));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const rows: { id: string; category: string; scale: number; clips: number; frames: number; probes: number; maximum: number; bakedMaximum: number; maximumAt: string; warnings: string[]; errors: string[] }[] = [];
const file = join(out, `catalog-volume-world-replay-${parts}-${part}${selected.size ? "-selected" : ""}.json`);
for (const [index, { id, category }] of manifest.entries.entries()) {
  if (index % parts !== part || (selected.size > 0 && !selected.has(id))) continue;
  const asset = read(join(catalog, folders.get(category)!, id, "🔣️.json")).asset as Asset;
  const scales = Object.entries(asset.volumes ?? {}).filter(([,volume]) => volume.status === "authored").map(([key]) => Number(key));
  const scale = scales.includes(50) ? 50 : scales[0] ?? 0;
  let frames = 0, probes = 0, maximum = 0, bakedMaximum = 0;
  let maximumAt = "";
  const warnings = new Set<string>();
  const errors: string[] = [];
  try {
    const doc = await modelOf(asset, { style: "realistic", scale, view: "light-solid", poses: [], clipSpace: "world" });
    for (const clip of asset.clips) {
      const timeline = frameTimes(clip);
      const points = new Set([0, Math.floor(timeline.length * .28), Math.floor(timeline.length * .64), timeline.length - 1]);
      for (const index of points) {
        const timeS = timeline[index]!;
        const drawing = evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS, space: "world" });
        const baked = poseModel(doc, { animation: clip.id, timeS });
        const live = clip.loop && (asset.thermal.respiration?.motion.length ?? 0) > 0;
        const replay = live ? poseModel(doc, { animation: clip.id, timeS, nodes: modelNodePoseOf(drawing) }) : baked;
        for (const { code, path } of replay.issues) warnings.add(`${clip.id}: ${code} ${path}`);
        for (const bone of asset.rig.bones) {
          const { o, u, v, w } = drawing.bones[bone.id]!.frame;
          const expected = new Matrix4().makeBasis(new Vector3(u.z, u.y, u.x), new Vector3(v.z, v.y, v.x), new Vector3(-w.z, -w.y, -w.x)).setPosition(o.z, o.y, o.x);
          const world = replay.world[bone.id];
          if (!world) throw Error(`${clip.id}: missing ${bone.id} at ${timeS}`);
          const error = Math.max(...expected.elements.map((n, i) => Math.abs(n - world[i]!)));
          bakedMaximum = Math.max(bakedMaximum, ...expected.elements.map((n, i) => Math.abs(n - baked.world[bone.id]![i]!)));
          if (!Number.isFinite(error)) throw Error(`${clip.id}: invalid ${bone.id} at ${timeS}`);
          if (error > maximum) {
            maximum = error;
            maximumAt = `${clip.id}/${bone.id} at ${timeS}`;
          }
          if (error > 1e-8 && errors.length < 10) errors.push(`${clip.id}: ${bone.id} at ${timeS} differs by ${error}`);
          probes++;
        }
        frames++;
      }
    }
  } catch (error) {
    errors.push(String(error));
  }
  rows.push({ id, category, scale, clips: asset.clips.length, frames, probes, maximum, bakedMaximum, maximumAt, warnings: [...warnings], errors });
  writeFileSync(file, JSON.stringify(rows));
  if (warnings.size || errors.length || rows.length % 20 === 0) console.log(id, rows.length, maximum, maximumAt, ...warnings, ...errors.slice(0,3));
}
const failures = rows.filter(row => row.errors.length || row.warnings.length);
console.log(`${rows.length} assets, ${rows.reduce((n,r) => n + r.clips,0)} clips, ${rows.reduce((n,r) => n + r.probes,0)} bone probes, ${failures.length} assets with errors`);
if (failures.length) process.exitCode = 1;
