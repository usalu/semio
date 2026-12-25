/** 🔮️ Third-party oracle of the mesh-edit fixture: three.js welds and triangulates, manifold-3d measures, meshoptimizer simplifies. */
import { describe, expect, test } from "bun:test";
import Module from "manifold-3d";
import { MeshoptSimplifier } from "meshoptimizer";
import { BoxGeometry, BufferAttribute, BufferGeometry, ShapeUtils, Triangle, Vector2, Vector3 } from "three";
import { mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import fixture from "../🧫️fixtures/🔣️.json";

type Triple = [number, number, number];
type Welded = { points: Vector3[]; triangles: Triple[] };

const wasm = await Module();
wasm.setup();
await MeshoptSimplifier.ready;

const weld = (positions: number[][], triangles: number[][]): Welded => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions.flat()), 3));
  geometry.setIndex(triangles.flat());
  const merged = mergeVertices(geometry, 1e-6);
  const attribute = merged.getAttribute("position");
  const index = Array.from(merged.getIndex()!.array);
  return {
    points: Array.from({ length: attribute.count }, (_, at) => new Vector3().fromBufferAttribute(attribute, at)),
    triangles: Array.from({ length: index.length / 3 }, (_, at) => index.slice(at * 3, at * 3 + 3) as Triple),
  };
};

const directedEdges = (triangles: Triple[]) => triangles.flatMap(([a, b, c]) => [[a, b], [b, c], [c, a]] as [number, number][]);

const rimEdges = (triangles: Triple[]) => {
  const edges = directedEdges(triangles);
  const all = new Set(edges.map(([a, b]) => `${a},${b}`));
  return edges.filter(([a, b]) => !all.has(`${b},${a}`));
};

const components = (triangles: Triple[]) => {
  const parent = new Map<number, number>();
  const root = (at: number): number => ((parent.get(at) ?? at) === at ? at : root(parent.get(at)!));
  for (const [a, b] of directedEdges(triangles)) parent.set(root(a), root(b));
  const groups = new Map<number, Triple[]>();
  for (const triangle of triangles) groups.set(root(triangle[0]), [...(groups.get(root(triangle[0])) ?? []), triangle]);
  return [...groups.values()];
};

const volume = ({ points, triangles }: Welded) => triangles.reduce((sum, [a, b, c]) => sum + points[a].dot(new Vector3().crossVectors(points[b], points[c])) / 6, 0);
const area = ({ points, triangles }: Welded) => triangles.reduce((sum, [a, b, c]) => sum + new Triangle(points[a], points[b], points[c]).getArea(), 0);
const used = (triangles: Triple[]) => new Set(triangles.flat()).size;

const solid = ({ points, triangles }: Welded) => {
  const kept = [...new Set(triangles.flat())];
  return new wasm.Manifold(new wasm.Mesh({ numProp: 3, vertProperties: new Float32Array(kept.flatMap((at) => points[at].toArray())), triVerts: new Uint32Array(triangles.flat().map((at) => kept.indexOf(at))) }));
};

const smooth = ({ points, triangles }: Welded, iterations: number, lambda: number, mu: number): Welded => {
  const near = points.map(() => new Set<number>());
  for (const [a, b] of directedEdges(triangles)) {
    near[a].add(b);
    near[b].add(a);
  }
  let current = points;
  for (let pass = 0; pass < iterations * 2; pass++) {
    const factor = Math.fround(pass % 2 ? mu : lambda);
    current = current.map((point, at) => point.clone().lerp([...near[at]].reduce((sum, other) => sum.add(current[other]), new Vector3()).divideScalar(near[at].size), factor));
  }
  return { points: current, triangles };
};

const meshOf = (name: string) => {
  const mesh = (fixture.meshes as unknown as Record<string, { positions: number[][]; uvs: number[][]; indices: number[][] }>)[name];
  return { mesh, welded: weld(mesh.positions, mesh.indices) };
};

describe("mesh-edit fixture", () => {
  test("the cube is the closed box three.js builds", () => {
    const box = new BoxGeometry(1, 1, 1, 2, 2, 2);
    box.deleteAttribute("normal");
    box.deleteAttribute("uv");
    const merged = mergeVertices(box);
    const { welded } = meshOf("cube");
    expect([welded.points.length, welded.triangles.length]).toEqual([merged.getAttribute("position").count, merged.getIndex()!.count / 3]);
    expect(volume(welded)).toBeCloseTo(1, 6);
    expect(solid(welded).volume()).toBeCloseTo(1, 6);
  });

  for (const { name, mesh: meshName, operation, expect: wanted } of fixture.cases as unknown as { name: string; mesh: string; operation: any; expect: Record<string, number> }[]) {
    test(name, () => {
      const { mesh, welded } = meshOf(meshName);
      let triangles = welded.triangles;
      let points = welded.points;
      let indices = mesh.indices;
      let filled = 0;
      let skipped = 0;
      let removed = 0;
      if (operation.kind === "deleteTriangles") {
        const gone = new Set<number>(operation.triangles);
        triangles = triangles.filter((_, at) => !gone.has(at));
        indices = indices.filter((_, at) => !gone.has(at));
      } else if (operation.kind === "flipNormals") {
        triangles = triangles.map(([a, b, c]) => [a, c, b]);
      } else if (operation.kind === "removeSmallComponents" || operation.kind === "keepLargestComponent") {
        const groups = components(triangles);
        const largest = Math.max(...groups.map((group) => group.length));
        const kept = groups.filter((group) => group.length >= (operation.minTriangles ?? largest));
        removed = groups.length - kept.length;
        const keys = new Set(kept.flat().map(String));
        indices = indices.filter((_, at) => keys.has(String(triangles[at])));
        triangles = kept.flat();
      } else if (operation.kind === "smooth") {
        points = smooth(welded, operation.iterations, operation.lambda, operation.mu).points;
      } else if (operation.kind === "simplify") {
        const [result] = MeshoptSimplifier.simplify(new Uint32Array(triangles.flat()), new Float32Array(points.flatMap((point) => point.toArray())), 3, operation.targetTriangles * 3, 0.01);
        triangles = Array.from({ length: result.length / 3 }, (_, at) => Array.from(result.slice(at * 3, at * 3 + 3)) as Triple);
      }
      let patch: Triple[] = [];
      let patched = 0;
      if (operation.kind === "fillHoles") {
        const next = new Map(rimEdges(triangles));
        while (next.size) {
          const loop: number[] = [];
          for (let at = next.keys().next().value!; next.has(at); ) {
            loop.push(at);
            const to = next.get(at)!;
            next.delete(at);
            at = to;
          }
          const lone = loop.length === 3 && triangles.some((triangle) => loop.every((point) => triangle.includes(point)));
          if (loop.length > operation.maxRimVertices || lone) {
            skipped++;
            continue;
          }
          const ring = [...loop].reverse();
          const normal = ring.reduce((sum, at, i) => sum.add(new Vector3().crossVectors(points[at], points[ring[(i + 1) % ring.length]])), new Vector3());
          const drop = [Math.abs(normal.x), Math.abs(normal.y), Math.abs(normal.z)].indexOf(Math.max(Math.abs(normal.x), Math.abs(normal.y), Math.abs(normal.z)));
          const flat = ring.map((at) => new Vector2(...(points[at].toArray().filter((_, axis) => axis !== drop) as [number, number])));
          const outward = drop === 1 ? -Math.sign(normal.getComponent(drop)) : Math.sign(normal.getComponent(drop));
          patch = patch.concat(
            ShapeUtils.triangulateShape(flat, []).map((corners) => {
              const [a, b, c] = corners as Triple;
              const turn = Math.sign(ShapeUtils.area([flat[a], flat[b], flat[c]]));
              return (turn === outward ? [ring[a], ring[b], ring[c]] : [ring[a], ring[c], ring[b]]) as Triple;
            }),
          );
          patched += loop.length - 2;
          filled++;
        }
      }
      const open = rimEdges(triangles).length;
      const whole = { points, triangles: [...triangles, ...patch] };
      const rim = filled ? 0 : open;
      const count = triangles.length + patched;
      const check = (key: string, actual: number, digits = 0) => {
        if (key in wanted) expect(actual).toBeCloseTo(wanted[key], digits || 9);
      };
      check("triangles", count);
      check("points", used(triangles));
      check("components", components(triangles).length);
      check("boundaryEdges", rim);
      check("holesFilled", filled);
      check("holesSkipped", skipped);
      check("componentsRemoved", removed);
      check("volume", volume(whole), 5);
      check("area", area(whole), 5);
      if ("maxTriangles" in wanted) expect(count).toBeLessThanOrEqual(wanted.maxTriangles);
      if ("vertices" in wanted) {
        const corners = operation.kind === "simplify" ? new Set(triangles.flatMap((triangle) => {
          const normal = new Triangle(...(triangle.map((at) => points[at]) as [Vector3, Vector3, Vector3])).getNormal(new Vector3());
          return triangle.map((at) => `${at}:${normal.toArray().map(Math.round)}`);
        })).size : new Set(indices.flat()).size + (filled ? patched + 2 * filled : 0);
        expect(corners).toBe(wanted.vertices);
      }
      if (rim === 0 && filled === 0 && wanted.volume !== undefined && wanted.volume > 0) {
        const manifold = solid(whole);
        expect(manifold.volume()).toBeCloseTo(wanted.volume, 5);
        expect(manifold.decompose().length).toBe(wanted.components ?? 1);
      }
    });
  }
});
