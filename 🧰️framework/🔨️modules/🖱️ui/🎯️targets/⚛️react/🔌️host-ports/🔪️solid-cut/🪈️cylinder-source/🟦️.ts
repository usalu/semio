/** 🪈️ Verifies a complete, faceted cylinder against its authored analytic band. */
import * as THREE from "three";
import { solidFaces, type CutTriangle } from "../🟦️.ts";
import type { CylinderBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🪈️cylinder/🟦️.ts";

/** 🔎️ Certifies full oriented side and center-fan caps in authored coordinates. */
export function* verifyCylinderGeometry(geometry: THREE.BufferGeometry, { frame, radius, lower, upper }: CylinderBand): Generator<void, boolean> {
  const values = [...frame.origin, ...frame.x, ...frame.y, ...frame.z, radius, lower, upper];
  if (!values.every(Number.isFinite) || !(radius > 0) || !(upper > lower)) return false;
  const origin = new THREE.Vector3(...frame.origin), x = new THREE.Vector3(...frame.x), y = new THREE.Vector3(...frame.y), z = new THREE.Vector3(...frame.z);
  if ([x, y, z].some(v => Math.abs(v.length() - 1) > 1e-8) || Math.abs(x.dot(y)) > 1e-8 || Math.abs(y.dot(z)) > 1e-8 || Math.abs(z.dot(x)) > 1e-8 || x.clone().cross(y).dot(z) < 1 - 1e-8) return false;
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || position.itemSize !== 3 || !(position.array instanceof Float32Array) || position.normalized) return false;
  const count = index?.count ?? position.count;
  if (count < 36 || count % 3 || count > 300000 || geometry.drawRange.start !== 0 || geometry.drawRange.count < count) return false;
  const tolerance = 2 ** -22 * (Math.max(...frame.origin.map(Math.abs), Math.abs(lower), Math.abs(upper)) + radius);
  if (tolerance > Math.min(radius, upper - lower) * 2e-5) return false;
  type Point = { p: [number, number, number]; ring: boolean; level: number; angle: number };
  const points = new Map<number, Point>(), trials: CutTriangle<null>[] = [];
  const point = (id: number): Point | undefined => {
    const known = points.get(id);
    if (known) return known;
    if (!Number.isInteger(id) || id < 0 || id >= position.count) return;
    const value = new THREE.Vector3().fromBufferAttribute(position, id).sub(origin);
    const a = value.dot(x), b = value.dot(y), h = value.dot(z), radial = Math.hypot(a, b);
    if (![a, b, h].every(Number.isFinite)) return;
    const level = Math.abs(h - lower) <= tolerance ? 0 : Math.abs(h - upper) <= tolerance ? 1 : -1;
    const ring = Math.abs(radial - radius) <= tolerance;
    if (level < 0 || (!ring && radial > tolerance)) return;
    const p: Point = { p: [ring ? a / radial : 0, ring ? b / radial : 0, level], ring, level, angle: Math.atan2(b, a) };
    points.set(id, p);
    return p;
  };
  const angle = (a: number, b: number) => Math.atan2(Math.sin(b - a), Math.cos(b - a));
  let side = 0, bottom = 0, top = 0;
  for (let i = 0; i < count; i += 3) {
    if (i % 192 === 0) yield;
    const a = point(index?.getX(i) ?? i), b = point(index?.getX(i + 1) ?? i + 1), c = point(index?.getX(i + 2) ?? i + 2);
    if (!a || !b || !c) return false;
    trials.push({ points: [a.p, b.p, c.p], source: null });
    if (a.level === b.level && b.level === c.level) {
      const corners = [a, b, c], centre = corners.findIndex(p => !p.ring);
      if (centre < 0 || corners.filter(p => !p.ring).length !== 1) return false;
      const delta = angle(corners[(centre + 1) % 3]!.angle, corners[(centre + 2) % 3]!.angle);
      if (!(Math.abs(delta) > 1e-10 && Math.abs(delta) < Math.PI - 1e-8) || Math.sign(delta) !== (a.level ? 1 : -1)) return false;
      if (a.level) top += delta; else bottom -= delta;
    } else {
      if (![a, b, c].every(p => p.ring)) return false;
      const db = angle(a.angle, b.angle), dc = angle(a.angle, c.angle);
      if (Math.abs(db) >= Math.PI - 1e-8 || Math.abs(dc) >= Math.PI - 1e-8) return false;
      const area = (db * (c.level - a.level) - dc * (b.level - a.level)) / 2;
      if (!(area > 1e-10) || Math.min(Math.abs(db), Math.abs(dc), Math.abs(db - dc)) > 1e-6) return false;
      side += area;
    }
  }
  if ([side, bottom, top].some(sum => Math.abs(sum - 2 * Math.PI) > 2e-5)) return false;
  try { yield* solidFaces(trials); } catch { return false; }
  return true;
}
