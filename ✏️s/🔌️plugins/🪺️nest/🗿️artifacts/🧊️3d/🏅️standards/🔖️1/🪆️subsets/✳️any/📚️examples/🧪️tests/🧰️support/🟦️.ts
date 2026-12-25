// 🧰️ Reads a `.nest3d` asset and checks its layout with three.js: bounds, containment, overlap, support, unload order and volume.

import { expect } from "bun:test";
import { Box3, Mesh, MeshBasicMaterial, BoxGeometry, BufferAttribute, BufferGeometry, Quaternion, Vector3 } from "three";

type Shape = { kind: "box"; width: number; depth: number; height: number } | { kind: "mesh"; positions: number[]; indices: number[] };
type Part = { id: string; shape: Shape; quantity: number; mass: number; unloadOrder?: number };
type Container = { id: string; shape: { kind: "box"; width: number; depth: number; height: number }; quantity: number; wallClearance: number; loadingSide: string; maxMass?: number };
type Rules = { clearance: number; gravity: boolean; minSupportRatio: number; lifoUnload: boolean; seed: number };
type Placement = { partId: string; copy: number; containerId: string; containerCopy: number; pose: Record<"x" | "y" | "z" | "qx" | "qy" | "qz" | "qw", number>; pinned: boolean };
export type Outcome = { parts: string[]; containers: string[]; copies: number; placed: number; pinned: number; placedMass: number; placedVolume: number; fillRatio: number; usedHeight: number; seed: number };

export function parse(text: string) {
  const [preamble, ...lines] = text.trimEnd().split("\n");
  expect(preamble).toBe("semio nest.nest3d.dsl v1");
  const of = <T>(keyword: string) => lines.filter((line) => line.startsWith(`${keyword} `)).map((line) => JSON.parse(line.slice(keyword.length + 1)) as T);
  return { rules: of<Rules>("rules")[0]!, parts: of<Part>("part"), containers: of<Container>("container"), placements: of<Placement>("placement") };
}

function geometry(shape: Shape): BufferGeometry {
  if (shape.kind === "box") return new BoxGeometry(shape.width, shape.depth, shape.height).translate(shape.width / 2, shape.depth / 2, shape.height / 2);
  const built = new BufferGeometry();
  built.setAttribute("position", new BufferAttribute(new Float64Array(shape.positions), 3));
  built.setIndex(shape.indices);
  return built;
}

/** 🧮️ Signed volume of the triangles; also asserts the surface is closed and consistently wound. */
function volume(built: BufferGeometry, weld: boolean): number {
  const position = built.getAttribute("position");
  const index = built.getIndex()!;
  const key = (i: number) => (weld ? `${position.getX(i)} ${position.getY(i)} ${position.getZ(i)}` : String(i));
  const edges = new Set<string>();
  let six = 0;
  for (let t = 0; t < index.count; t += 3) {
    const corners = [0, 1, 2].map((k) => index.getX(t + k));
    const [a, b, c] = corners.map((i) => new Vector3().fromBufferAttribute(position, i)) as [Vector3, Vector3, Vector3];
    six += a.dot(b.clone().cross(c));
    corners.forEach((from, k) => edges.add(`${key(from)}>${key(corners[(k + 1) % 3]!)}`));
  }
  expect(edges.size).toBe(index.count);
  for (const edge of edges) expect(edges.has(edge.split(">").reverse().join(">"))).toBe(true);
  return six / 6;
}

export function checkExample(asset: string, outcome: Outcome): void {
  const { rules, parts, containers, placements } = parse(asset);
  expect(parts.map((part) => part.id)).toEqual([...outcome.parts]);
  expect(parts.map((part) => part.id)).toEqual(parts.map((part) => part.id).sort());
  expect(containers.map((container) => container.id)).toEqual(outcome.containers);
  expect(rules.seed).toBe(outcome.seed);
  expect(parts.reduce((sum, part) => sum + part.quantity, 0)).toBe(outcome.copies);
  expect(placements.length).toBe(outcome.placed);
  expect(placements.filter((row) => row.pinned).length).toBe(outcome.pinned);

  let placedVolume = 0;
  let placedMass = 0;
  const boxes = placements.map((row) => {
    const part = parts.find((candidate) => candidate.id === row.partId)!;
    const container = containers.find((candidate) => candidate.id === row.containerId)!;
    expect(row.copy).toBeLessThan(part.quantity);
    expect(row.containerCopy).toBeLessThan(container.quantity);
    const built = geometry(part.shape);
    const signed = volume(built, part.shape.kind === "box");
    expect(signed).toBeGreaterThan(0);
    placedVolume += signed;
    placedMass += part.mass;
    const mesh = new Mesh(built, new MeshBasicMaterial());
    mesh.position.set(row.pose.x, row.pose.y, row.pose.z);
    mesh.quaternion.copy(new Quaternion(row.pose.qx, row.pose.qy, row.pose.qz, row.pose.qw));
    mesh.updateMatrixWorld(true);
    const bounds = new Box3().setFromObject(mesh, true);
    const wall = container.wallClearance;
    const inside = new Box3(new Vector3(wall, wall, rules.gravity ? 0 : wall), new Vector3(container.shape.width - wall, container.shape.depth - wall, container.shape.height - wall)).expandByScalar(1e-6);
    expect(inside.containsBox(bounds)).toBe(true);
    return { bounds, part, row };
  });

  for (const [i, a] of boxes.entries()) {
    for (const b of boxes.slice(i + 1)) {
      if (a.row.containerId !== b.row.containerId || a.row.containerCopy !== b.row.containerCopy) continue;
      const grown = a.bounds.clone().expandByScalar(rules.clearance - 1e-6);
      expect(grown.intersectsBox(b.bounds)).toBe(false);
      if (rules.lifoUnload && a.part.unloadOrder !== undefined && b.part.unloadOrder !== undefined && a.part.unloadOrder < b.part.unloadOrder) {
        expect(a.bounds.min.x).toBeGreaterThanOrEqual(b.bounds.max.x - 1e-6);
      }
    }
    if (rules.gravity && a.bounds.min.z > 1e-6) {
      const area = (box: Box3) => (box.max.x - box.min.x) * (box.max.y - box.min.y);
      const supported = boxes.reduce((sum, b) => {
        if (Math.abs(b.bounds.max.z - a.bounds.min.z) > 1e-6) return sum;
        const width = Math.min(a.bounds.max.x, b.bounds.max.x) - Math.max(a.bounds.min.x, b.bounds.min.x);
        const depth = Math.min(a.bounds.max.y, b.bounds.max.y) - Math.max(a.bounds.min.y, b.bounds.min.y);
        return sum + Math.max(0, width) * Math.max(0, depth);
      }, 0);
      expect(supported / area(a.bounds)).toBeGreaterThanOrEqual(rules.minSupportRatio);
    }
  }

  const used = new Set(placements.map((row) => row.containerId));
  const capacity = containers.filter((container) => used.has(container.id)).reduce((sum, { shape }) => sum + shape.width * shape.depth * shape.height, 0);
  expect(placedVolume).toBeCloseTo(outcome.placedVolume, 3);
  expect(placedMass).toBeCloseTo(outcome.placedMass, 6);
  expect(placedVolume / capacity).toBeCloseTo(outcome.fillRatio, 6);
  expect(Math.max(...boxes.map((box) => box.bounds.max.z))).toBeCloseTo(outcome.usedHeight, 6);
}
