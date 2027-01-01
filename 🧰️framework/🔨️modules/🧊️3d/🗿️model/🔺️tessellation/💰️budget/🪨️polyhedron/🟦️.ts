/** 🪨️ Bounded, topology-preserving edge collapses for an explicitly budgeted model. */
import type { Operation, PolyhedronSolid } from "../../../🧬️schema/🟦️.ts";
import { cross, dot, normalize, sub, type V3 } from "../../../🧮️math/🟦️.ts";
import { Pace } from "../../../⏱️operation/🟦️.ts";

type Face = PolyhedronSolid["triangles"][number];
const sharedNormalLimit = 0.5;
const faceKey = (face: Face): string => [...face].sort((a, b) => a - b).join("/");

/** 🔺️ Keep provenance and crease geometry while reducing faces that can move within the allotted distance. */
export function simplifyBudgetPolyhedron(solid: PolyhedronSolid, withinM: number, operation: Operation): PolyhedronSolid {
  const { vertices } = solid;
  const maxScale = Math.max(...(solid.transform?.scale ?? [1, 1, 1]).map(Math.abs));
  const limit = withinM / maxScale;
  if (solid.triangles.length < 6 || !Number.isFinite(limit) || limit <= 0) return solid;
  const pace = new Pace(operation);
  const faces: (Face | null)[] = [...solid.triangles];
  const incident = vertices.map(() => new Set<number>());
  const radius = new Float64Array(vertices.length);
  const normal = ([a, b, c]: Face): V3 => normalize(cross(sub(vertices[b]!, vertices[a]!), sub(vertices[c]!, vertices[a]!)));
  const normals = solid.triangles.map(normal);
  for (const [id, face] of solid.triangles.entries()) {
    pace.tick();
    for (const vertex of face) incident[vertex]!.add(id);
  }
  const sharpness = incident.map(ids => {
    const [first, ...others] = ids;
    return first === undefined ? 0 : others.reduce((sharp, id) => Math.max(sharp, 1 - dot(normals[first]!, normals[id]!)), 0);
  });
  const collapse = (from: number, to: number, length: number): boolean => {
    const error = length + radius[from]!;
    if (error > limit) return false;
    const source = incident[from]!, target = incident[to]!;
    const shared = [...source].filter(id => target.has(id));
    if (shared.length !== 2) return false;
    const sharedSides = new Set(shared.flatMap(id => faces[id]!.filter(vertex => vertex !== from && vertex !== to)));
    if (sharedSides.size !== 2 || dot(normals[shared[0]!]!, normals[shared[1]!]!) < sharedNormalLimit) return false;
    const targetNeighbors = new Set([...target].flatMap(id => faces[id]!));
    if ([...source].some(id => faces[id]!.some(vertex => vertex !== from && vertex !== to && targetNeighbors.has(vertex) && !sharedSides.has(vertex)))) return false;
    const keys = new Set([...target].filter(id => !source.has(id)).map(id => faceKey(faces[id]!)));
    const replacement: { id: number; face: Face; normal: V3 }[] = [];
    for (const id of source) {
      pace.tick();
      if (target.has(id)) continue;
      const [a, b, c] = faces[id]!;
      const face: Face = [a === from ? to : a, b === from ? to : b, c === from ? to : c];
      const orientation = normal(face);
      const key = faceKey(face);
      if (keys.has(key) || dot(normals[id]!, orientation) <= 0) return false;
      keys.add(key);
      replacement.push({ id, face, normal: orientation });
    }
    for (const id of shared) {
      for (const vertex of faces[id]!) incident[vertex]!.delete(id);
      faces[id] = null;
    }
    source.clear();
    for (const row of replacement) {
      target.add(row.id);
      faces[row.id] = row.face;
      normals[row.id] = row.normal;
    }
    radius[to] = Math.max(radius[to]!, error);
    return true;
  };
  let changed = false;
  for (let pass = 0; pass < 3; pass++) {
    let collapsed = false;
    const seen = new Set<string>();
    const edges: { a: number; b: number; distance: number }[] = [];
    for (const face of faces) {
      pace.tick();
      if (!face) continue;
      for (const [index, a] of face.entries()) {
        const b = face[(index + 1) % 3]!;
        const key = a < b ? `${a}/${b}` : `${b}/${a}`;
        if (seen.has(key)) continue;
        seen.add(key);
        const distance = Math.hypot(...sub(vertices[a]!, vertices[b]!));
        if (distance > 0 && distance <= limit) edges.push({ a, b, distance });
      }
    }
    edges.sort((first, second) => first.distance - second.distance);
    for (const { a, b, distance } of edges) {
      pace.tick();
      const [from, to] = sharpness[a]! <= sharpness[b]! ? [a, b] : [b, a];
      if (collapse(from, to, distance) || collapse(to, from, distance)) collapsed = true;
    }
    if (!collapsed) break;
    changed = true;
  }
  if (!changed) return solid;
  const compact: PolyhedronSolid["vertices"][number][] = [];
  const mapping = incident.map((ids, index) => ids.size ? compact.push(vertices[index]!) - 1 : -1);
  const triangles = faces.flatMap(face => face ? [[mapping[face[0]]!, mapping[face[1]]!, mapping[face[2]]!] as const] : []);
  return { ...solid, vertices: compact, triangles };
}
