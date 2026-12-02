/** 🛞 Travels with planted mechanical wheel axles and integrates the rolling distance of each tread. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";
import type { Asset, AuthoredRepresentation } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { flattenGeometry, evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const categories = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const from = (p: { x: number; y: number; z: number }) => new Vector3(p.x, p.y, p.z);
const up = new Vector3(0, 1, 0);
const personal = process.argv.includes("--personal");
const rows = [];
for (const { id, category } of manifest.entries) {
  if (personal ? category !== "humans" : ["humans", "animals", "vegetation"].includes(category)) continue;
  const asset = read(join(catalog, categories.get(category)!, id, "🔣️.json")).asset as Asset;
  const drawing = (asset.representations["100"] as AuthoredRepresentation | undefined)?.geometry;
  const wheels = asset.rig.bones.flatMap(bone => {
    const wheel = (personal ? /(?:^|-)wheels?(?:-|$)|^ws-|^caster/u : /^(wheel|ws-|trolley-wheels|case-wheels|caster)/u).test(bone.id) && !bone.id.startsWith("wheel-patch-") && bone.joint.type === "revolute";
    const fridge = id === "used-fridge-freezer" && bone.id === "truck-base";
    if (!wheel && !fridge) return [];
    const rim = drawing?.elevation.find(shape => shape.bone === bone.id && /^tyre|^wheel/u.test(shape.id));
    const radius = bone.lengthM || (rim === undefined ? 0 : Math.max(...flattenGeometry(rim).rings.flat().map(({ x, y }) => Math.hypot(x, y))));
    if (radius === 0) return [];
    const contacts = asset.anchors.filter(anchor => anchor.kind === "contact" && (anchor.bone === bone.id || anchor.bone === bone.parent)).map(anchor => anchor.id);
    return [{ bone, radius, contacts }];
  });
  if (wheels.length === 0) continue;
  for (const clip of asset.clips) {
    const counts = wheels.map(wheel => ({ id: wheel.bone.id, radius: wheel.radius, total: 0, rolled: 0, gap: 0, drift: 0, active: 0 }));
    let previous = evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS: 0, space: "world" });
    for (let i = 1; i <= 800; i++) {
      const current = evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS: clip.durationS * i / 800, space: "world" });
      for (const [j, wheel] of wheels.entries()) {
        const first = previous.bones[wheel.bone.id]!.frame;
        const second = current.bones[wheel.bone.id]!.frame;
        const contacts = wheel.contacts.length > 0 && wheel.contacts.some(id => previous.contacts.includes(id) && current.contacts.includes(id));
        if (!contacts && Math.max(Math.abs(first.o.y - wheel.radius), Math.abs(second.o.y - wheel.radius)) > 0.025) continue;
        const axis = from(first.w).add(from(second.w)).normalize();
        if (Math.abs(axis.y) > 0.15) continue;
        const direction = up.clone().cross(axis).normalize();
        const movement = from(second.o).sub(from(first.o));
        const forward = movement.dot(direction);
        const radialA = from(first.u).projectOnPlane(axis).normalize();
        const radialB = from(second.u).projectOnPlane(axis).normalize();
        const angle = Math.atan2(radialA.clone().cross(radialB).dot(axis), radialA.dot(radialB));
        const travelled = -wheel.radius * angle;
        const count = counts[j]!;
        count.active++;
        count.total += Math.abs(forward);
        count.rolled += Math.abs(travelled);
        count.gap += Math.abs(forward - travelled);
        count.drift += Math.abs(movement.dot(axis));
      }
      previous = current;
    }
    for (const count of counts.filter(row => row.total > 0.1 || (personal && row.rolled > 0.1))) rows.push({ asset: id, clip: clip.id, ...count });
  }
}
writeFileSync(join(import.meta.dir, "🗑️generated", personal ? "personal-wheel-motion.json" : "mechanical-wheel-motion.json"), JSON.stringify(rows));
for (const row of rows.filter(row => row.gap > 0.005 && row.gap / Math.max(row.total, row.rolled) > 0.04).sort((a, b) => b.gap - a.gap)) console.log(row.asset, row.clip, row.id, row.radius.toFixed(3), row.total.toFixed(3), row.rolled.toFixed(3), row.gap.toFixed(3), row.drift.toFixed(3));
console.log("Planted rolling wheel and clip combinations", rows.length);
