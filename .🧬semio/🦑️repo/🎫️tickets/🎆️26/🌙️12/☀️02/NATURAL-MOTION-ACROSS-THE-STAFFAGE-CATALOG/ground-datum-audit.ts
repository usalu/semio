/** 🌔️ Audits authored ground shadow elevations against the source rig's default physical ground. */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Asset, AuthoredRepresentation } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing, flattenGeometry } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restFrames } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { samplePose } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const distant = (lo: number, hi: number) => lo > 0 ? lo : hi < 0 ? -hi : 0;
const rows: {id:string; style:string; scale:string; shape:string; firstPose:string; firstGround:string; contacts:number; baselineY:number; low:number; high:number; originalLow?:number; originalHigh?:number; frame:number[]; kind:string; distanceM:number; adjustedM:number}[] = [];
for (const { id, category } of manifest.entries) {
  const dir = join(catalog, folders.get(category)!, id);
  const asset = read(join(dir, "🔣️.json")).asset as Asset;
  const first = asset.poses[0]!;
  const rest = restFrames(asset.rig);
  const baselineY = first.ground === "auto" && first.contacts.length > 0 ? samplePose(asset, first).root.y : 0;
  for (const style of ["aquarell","manga"]) {
    const palette = read(join(catalog, "🎭️styles", style, "🔣️.json")).style;
    const doc = read(join(dir, "🎭️styles", style, "🔣️.json"));
    for (const [scale, rep] of Object.entries(doc.rendition.representations as Record<string, AuthoredRepresentation>)) {
      const elevation = rep.geometry?.elevation ?? [];
      if (elevation.every(shape => !shape.groundProjection)) continue;
      const original = elevation.map(shape => shape.groundProjection ? { ...shape, groundProjection: undefined } : shape);
      const placed = new Map(evaluateDrawing(asset, { kind: "pose", pose: first.id }, { kind: "scale", scale: { denominator: Number(scale) } }, { style: palette, rendition: { ...doc.rendition, representations: { ...doc.rendition.representations, [scale]: { ...rep, geometry: { ...rep.geometry, elevation: original } } } } }).shapes.elevation.map(shape => [shape.shape.id, shape.rings.flat().map(p => p.y)]));
      for (const shape of elevation) {
        if (!shape.groundProjection) continue;
        const { o, u, v } = rest[shape.bone]!.frame;
        const ys = flattenGeometry(shape).rings.flat().map(point => o[1] + point.x * u[1] + point.y * v[1]);
        const lo = Math.min(...ys), hi = Math.max(...ys);
        if (!Number.isFinite(lo + hi)) continue;
        rows.push({ id, style, scale, shape:shape.id, firstPose:first.id, firstGround:first.ground, contacts:first.contacts.length, baselineY, low:lo, high:hi, originalLow:Math.min(...(placed.get(shape.id) ?? [])), originalHigh:Math.max(...(placed.get(shape.id) ?? [])), frame:[o[0],o[1],u[0],u[1],v[0],v[1]], kind:shape.kind, distanceM:distant(lo,hi), adjustedM:distant(lo+baselineY,hi+baselineY) });
      }
    }
  }
}
writeFileSync(join(import.meta.dir, "🗑️generated", "ground-datum-audit.json"), JSON.stringify(rows));
for (const [label, keep] of [["farther", (x: typeof rows[number]) => x.adjustedM > x.distanceM+0.02],["closer", (x: typeof rows[number]) => x.distanceM > x.adjustedM+0.02]] as const) {
  const group = rows.filter(keep);
  console.log(label, group.length, [...new Set(group.map(x=>x.id))].join(" "));
}
console.log("Ground elevation contours", rows.length);
