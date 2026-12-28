/** 🪨️ Indexed botanical, sculptural and built surfaces retain their authored facets at every quality. */
import type { Operation, PolyhedronSolid } from "../../🧬️schema/🟦️.ts";
import { cross, dot, normalize, sub, type V3 } from "../../🧮️math/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";
import { Pace, silentOperation } from "../../⏱️operation/🟦️.ts";
import type { Geometry } from "../🧱️builder/🟦️.ts";

const unit = (n: V3): V3 => {
  const scale = Math.max(Math.abs(n[0]), Math.abs(n[1]), Math.abs(n[2]));
  return scale > 0 ? normalize([n[0] / scale, n[1] / scale, n[2] / scale]) : [0, 0, 0];
};

/** 🔺️ Area-weighted vertex normals over the solid's outward triangular shell: smooth everywhere, or with `creaseDeg` smooth only between faces that meet at most at that angle, so a sharper edge keeps one vertex per side. */
export function tessellatePolyhedron(s: PolyhedronSolid, operation: Operation = silentOperation): Geometry {
  const pace = new Pace(operation);
  const areas = s.triangles.map(([a, b, c]) => {
    pace.tick();
    return cross(sub(s.vertices[b]!, s.vertices[a]!), sub(s.vertices[c]!, s.vertices[a]!));
  });
  const around: number[][] = s.vertices.map(() => []);
  s.triangles.forEach((corners, t) => corners.forEach((v) => around[v]!.push(t)));
  const sum = (faces: readonly number[]): V3 => faces.reduce<V3>((n, t) => [n[0] + areas[t]![0], n[1] + areas[t]![1], n[2] + areas[t]![2]], [0, 0, 0]);
  if (s.creaseDeg === undefined) {
    const normals = around.flatMap((faces) => {
      pace.tick();
      return unit(sum(faces));
    });
    return { positions: s.vertices.flatMap((v) => [...v]), normals, indices: s.triangles.flatMap((corners) => [...corners]) };
  }
  const flat = areas.map(unit), limit = portable.cos((s.creaseDeg * Math.PI) / 180) - 1e-9;
  const positions: number[] = [], normals: number[] = [], indices: number[] = [];
  const made = s.vertices.map(() => new Map<string, number>());
  s.triangles.forEach((corners, t) => {
    pace.tick();
    for (const v of corners) {
      const faces = around[v]!.filter((other) => dot(flat[other]!, flat[t]!) >= limit), key = faces.join();
      let index = made[v]!.get(key);
      if (index === undefined) {
        index = positions.length / 3;
        made[v]!.set(key, index);
        positions.push(...s.vertices[v]!);
        normals.push(...unit(sum(faces)));
      }
      indices.push(index);
    }
  });
  return { positions, normals, indices };
}
