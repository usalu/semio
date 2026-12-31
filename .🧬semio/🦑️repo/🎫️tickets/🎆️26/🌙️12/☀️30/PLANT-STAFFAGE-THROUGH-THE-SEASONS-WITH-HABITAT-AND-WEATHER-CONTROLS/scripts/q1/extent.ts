/** 📏️ extent.ts <asset> [other asset json] [scale]: the box of the polyhedra, lofts and ellipsoids of a body in the default pose, per id prefix, to compare a rebuilt body with the one before. */
import { readFileSync } from "node:fs";
import { openAsset, world, type Vec } from "./base.ts";
const [id, other, scale = "50"] = process.argv.slice(2);
const { asset, frames } = openAsset(id!);
const body = ((other === undefined || other === "-" ? asset : JSON.parse(readFileSync(other, "utf8")).asset).volumes[scale] as { body: any[] }).body;
const boxes = new Map<string, number[]>();
for (const solid of body) {
  const points: Vec[] = solid.kind === "polyhedron" ? solid.vertices : solid.kind === "loft" ? solid.sections.map((s: any) => s.at) : solid.kind === "capsule" ? [solid.p0, solid.p1] : solid.kind === "ellipsoid" ? [solid.transform?.translation ?? [0, 0, 0]] : [];
  const key = solid.id.split("-")[0]!;
  const box = boxes.get(key) ?? [Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity];
  for (const p of points) { const w = world(frames[solid.bone]!, p); for (let k = 0; k < 3; k++) { box[2 * k] = Math.min(box[2 * k]!, w[k]!); box[2 * k + 1] = Math.max(box[2 * k + 1]!, w[k]!); } }
  boxes.set(key, box);
}
for (const [key, box] of boxes) console.log(key.padEnd(10), box.map((v) => v.toFixed(3)).join("  "));
