/** 🔺️ Tessellation of procedural solids into resolved meshes: transform, repeat copies, rigid or weighted binding, deterministic output, CCW outward winding.
 *
 * Per solid: raw geometry in the node frame, then `transform` (scale, rotation, translation), then the k-th repeat copy applies the step `translate(translation) * rotateAbout(origin, rotationAxis, rotationRad)` k times.
 * Rigid solids (no `weights`) become primitives of one mesh per node (mesh id = node id, merged per material) in node-local coordinates. Weighted solids are brought into model space with the rest world matrix of their node, blended uniformly
 * over at most four joints, and gathered in one skin (`skin`) on one mesh (`skinned`) carried by a new identity root node (`skinned`), with inverse bind matrices of the rest pose.
 * With scenes, a solid belongs to the scenes of its node; weighted solids are grouped by that scene set into one mesh and one identity root node per distinct set (`skinned`, or `skinned-<scene>-<scene>` when several sets exist) that joins each of its scenes; all groups share the one skin. With `option.scene` only that scene is tessellated ({@link selectScene}). With `option.budget` the tessellated solids are held to a triangle budget ({@link meshingWithin}).
 * A solid with a `shell` also gives a second primitive in the shell material (marked `shell`, range id `<solid>-hull`): the same vertices pushed along their smoothed directions (watertight at creases), wound inward, on the same mesh or skin joints and weights (see `shellOf`).
 * Every primitive lists in `solids` which solid produced which contiguous index range (solid order, covering all indices).
 * @see ../🧬️schema/🟦️.ts */
import type { Mesh, ModelDocument, Node, Operation, Primitive, PrimitiveSolid, Quality, Scene, Skin, Slug } from "../🧬️schema/🟦️.ts";
import { selectScene, sceneIdsOfNodes, type SceneOption } from "../🎞️scenes/🟦️.ts";
import { identity4, invert4 } from "../🧮️math/🟦️.ts";
import { CancelledError, Pace, silentOperation } from "../⏱️operation/🟦️.ts";
import { validateModel } from "../✅️validation/🟦️.ts";
import { type Geometry } from "./🧱️builder/🟦️.ts";
import { restWorldMatrices, tessellateSolid } from "./🧱️solid/🟦️.ts";
import { meshingWithin, type TriangleBudget } from "./💰️budget/🟦️.ts";

/** 🩺️ Thrown by `tessellate` when `validateModel` reports errors. */
export class ModelInvalidError extends Error {
  readonly issues: readonly import("../🧬️schema/🟦️.ts").Issue[];
  constructor(issues: readonly import("../🧬️schema/🟦️.ts").Issue[]) {
    super(`invalid model: ${issues.filter((i) => i.severity === "error").map((i) => `${i.code} at ${i.path}`).join("; ")}`);
    this.issues = issues;
    this.name = "ModelInvalidError";
  }
}

export { CancelledError, silentOperation };

type Accumulator = { material: Slug; shell?: true; positions: number[]; normals: number[]; joints?: number[]; weights?: number[]; indices: number[]; solids: PrimitiveSolid[] };

const append = (acc: Accumulator, id: Slug, g: Geometry, pace: Pace, joints?: number[], weights?: number[]) => {
  pace.tick(g.positions.length + g.indices.length);
  const offset = acc.positions.length / 3;
  if (g.indices.length > 0) acc.solids.push({ id, first: acc.indices.length, count: g.indices.length });
  for (const v of g.positions) acc.positions.push(v);
  for (const v of g.normals) acc.normals.push(v);
  for (const i of g.indices) acc.indices.push(i + offset);
  if (joints && weights) {
    const vertices = g.positions.length / 3;
    for (let i = 0; i < vertices; i++) {
      acc.joints!.push(...joints);
      acc.weights!.push(...weights);
    }
  }
};

const WELD = 1e-7;

const norm = (x: number, y: number, z: number): number => Math.sqrt(x * x + y * y + z * z);

/** 📐️ The angle in [0, pi] of the vector pair with cross length `s` and dot `c`, from plain double arithmetic only (an odd polynomial of the smaller-over-larger ratio, error below 1e-5 rad), so the bits are identical on every engine and the weights of {@link smoothedNormals} cost no transcendental call. */
const cornerAngle = (s: number, c: number): number => {
  const a = Math.abs(c), hi = s > a ? s : a, lo = s > a ? a : s;
  if (hi === 0) return 0;
  const r = lo / hi, q = r * r;
  const t = r * (0.9998660 + q * (-0.3302995 + q * (0.1801410 + q * (-0.0851330 + q * 0.0208351))));
  const u = s > a ? Math.PI / 2 - t : t;
  return c < 0 ? Math.PI - u : u;
};

/** 🧲️ The smoothed direction of every vertex: the normalised sum of the unit face normals of all triangles that share its position (welded within {@link WELD}), each weighted by its corner angle so a quad split along either diagonal counts the same; a vertex without a usable face keeps its own normal. */
export function smoothedNormals(g: Geometry): number[] {
  const P = g.positions, count = P.length / 3;
  const group = new Uint32Array(count);
  const groups = new Map<string, number>();
  for (let i = 0; i < count; i++) {
    const key = `${Math.round(P[3 * i]! / WELD)},${Math.round(P[3 * i + 1]! / WELD)},${Math.round(P[3 * i + 2]! / WELD)}`;
    let id = groups.get(key);
    if (id === undefined) groups.set(key, (id = groups.size));
    group[i] = id;
  }
  const sums = new Float64Array(3 * groups.size);
  const ids = [0, 0, 0];
  const e = new Float64Array(9);
  for (let t = 0; t < g.indices.length; t += 3) {
    for (let k = 0; k < 3; k++) ids[k] = g.indices[t + k]!;
    for (let k = 0; k < 3; k++) for (let d = 0; d < 3; d++) e[3 * k + d] = P[3 * ids[(k + 1) % 3]! + d]! - P[3 * ids[k]! + d]!;
    const cx = e[1]! * -e[8]! - e[2]! * -e[7]!, cy = e[2]! * -e[6]! - e[0]! * -e[8]!, cz = e[0]! * -e[7]! - e[1]! * -e[6]!;
    const area = norm(cx, cy, cz);
    if (area < 1e-18) continue;
    for (let k = 0; k < 3; k++) {
      const ax = e[3 * k]!, ay = e[3 * k + 1]!, az = e[3 * k + 2]!;
      const j = (k + 2) % 3, bx = -e[3 * j]!, by = -e[3 * j + 1]!, bz = -e[3 * j + 2]!;
      const angle = cornerAngle(norm(ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx), ax * bx + ay * by + az * bz);
      const at = 3 * group[ids[k]!]!, w = angle / area;
      sums[at] += cx * w;
      sums[at + 1] += cy * w;
      sums[at + 2] += cz * w;
    }
  }
  const out = new Array<number>(3 * count);
  for (let i = 0; i < count; i++) {
    const at = 3 * group[i]!;
    const length = norm(sums[at]!, sums[at + 1]!, sums[at + 2]!);
    for (let d = 0; d < 3; d++) out[3 * i + d] = length > 1e-12 ? sums[at + d]! / length : g.normals[3 * i + d]!;
  }
  return out;
}

/** 🫧️ The outline shell of a geometry: every vertex pushed `offset` along its smoothed direction ({@link smoothedNormals}), so positions shared across a crease stay shared and the hull is watertight wherever the solid is; the normals are reversed and every triangle wound the other way, so the copy faces inward and a viewer that culls back faces draws only its rim behind the solid. */
export function shellOf(g: Geometry, offset: number): Geometry {
  const direction = smoothedNormals(g);
  const positions = g.positions.map((v, i) => v + direction[i]! * offset);
  const indices: number[] = [];
  for (let t = 0; t < g.indices.length; t += 3) indices.push(g.indices[t]!, g.indices[t + 2]!, g.indices[t + 1]!);
  return { positions, normals: g.normals.map((n) => -n), indices };
}

const primitiveOf = (acc: Accumulator): Primitive => ({
  mode: "triangles",
  material: acc.material,
  ...(acc.shell ? { shell: true } : {}),
  positions: acc.positions,
  normals: acc.normals,
  ...(acc.joints ? { joints: acc.joints, weights: acc.weights! } : {}),
  indices: acc.indices,
  solids: acc.solids,
});

const unique = (base: string, used: Set<string>): string => {
  let id = base, n = 2;
  while (used.has(id)) id = `${base}-${n++}`;
  used.add(id);
  return id;
};

const VALIDATION_SHARE = 0.05;
const BUDGET_SHARE = 0.1;
const yieldToLoop = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/** 🏭️ Turns every solid into primitives (see module docs); the result carries no solids. Rejects with {@link CancelledError} when cancelled (checked between solids, inside validation and inside every solid's tessellation) and {@link ModelInvalidError} when the document has errors. */
export async function tessellate(source: ModelDocument, quality: Quality, operation: Operation = silentOperation, option: SceneOption & { readonly budget?: TriangleBudget } = {}): Promise<ModelDocument> {
  const pace = new Pace(operation);
  const issues = validateModel(source, { report: (f) => operation.report(f * VALIDATION_SHARE), cancelled: () => operation.cancelled() });
  if (issues.some((i) => i.severity === "error")) throw new ModelInvalidError(issues);
  const document = option.scene === undefined ? source : selectScene(source, option.scene);
  if (document.solids.length === 0) return document;
  const sceneOfNode = sceneIdsOfNodes(document);
  const world = restWorldMatrices(document.nodes);
  const nodeIndex = new Map(document.nodes.map((n, i) => [n.id, i]));
  const rigid = new Map<Slug, Map<Slug, Accumulator>>();
  const skinned = new Map<string, Map<Slug, Accumulator>>();
  const jointOrder: Slug[] = [];
  const budgetShare = option.budget === undefined ? 0 : BUDGET_SHARE;
  const meshStart = VALIDATION_SHARE + budgetShare;
  const meshing = option.budget === undefined ? undefined : await meshingWithin(document.solids, quality, option.budget, { report: (fraction) => operation.report(VALIDATION_SHARE + fraction * budgetShare), cancelled: () => operation.cancelled() });
  const meshOf = (solid: (typeof document.solids)[number], extra: ReturnType<typeof identity4>): Geometry => (meshing === undefined ? tessellateSolid(solid, quality, extra, operation) : meshing.mesh(solid, extra, operation));
  let clock = Date.now();
  for (let i = 0; i < document.solids.length; i++) {
    if (operation.cancelled()) throw new CancelledError();
    operation.report(meshStart + ((1 - meshStart) * i) / document.solids.length);
    if (Date.now() - clock > 16) {
      await yieldToLoop();
      clock = Date.now();
      if (operation.cancelled()) throw new CancelledError();
    }
    const solid = document.solids[i]!;
    if (solid.weights && solid.weights.length > 0) {
      const live = solid.weights.filter((w) => w.weight > 0).slice(0, 4);
      const total = live.reduce((s, w) => s + w.weight, 0);
      const joints = live.map((w) => {
        let at = jointOrder.indexOf(w.node);
        if (at < 0) at = jointOrder.push(w.node) - 1;
        return at;
      });
      const weights = live.map((w) => w.weight / total);
      while (joints.length < 4) {
        joints.push(0);
        weights.push(0);
      }
      const key = (sceneOfNode.get(solid.node) ?? []).join("\u0000");
      const perMaterial = skinned.get(key) ?? new Map<Slug, Accumulator>();
      skinned.set(key, perMaterial);
      const acc = perMaterial.get(solid.material) ?? { material: solid.material, positions: [], normals: [], joints: [], weights: [], indices: [], solids: [] };
      perMaterial.set(solid.material, acc);
      const geometry = meshOf(solid, world.get(solid.node)!);
      append(acc, solid.id, geometry, pace, joints, weights);
      if (solid.shell !== undefined) {
        const hull = perMaterial.get(solid.shell.material) ?? { material: solid.shell.material, shell: true as const, positions: [], normals: [], joints: [], weights: [], indices: [], solids: [] };
        perMaterial.set(solid.shell.material, hull);
        append(hull, `${solid.id}-hull`, shellOf(geometry, solid.shell.offsetM), pace, joints, weights);
      }
    } else {
      const perNode = rigid.get(solid.node) ?? new Map<Slug, Accumulator>();
      rigid.set(solid.node, perNode);
      const acc = perNode.get(solid.material) ?? { material: solid.material, positions: [], normals: [], indices: [], solids: [] };
      perNode.set(solid.material, acc);
      const geometry = meshOf(solid, identity4());
      append(acc, solid.id, geometry, pace);
      if (solid.shell !== undefined) {
        const hull = perNode.get(solid.shell.material) ?? { material: solid.shell.material, shell: true as const, positions: [], normals: [], indices: [], solids: [] };
        perNode.set(solid.shell.material, hull);
        append(hull, `${solid.id}-hull`, shellOf(geometry, solid.shell.offsetM), pace);
      }
    }
  }
  const usedMeshes = new Set(document.meshes.map((m) => m.id));
  const meshes: Mesh[] = [...document.meshes];
  const nodes: Node[] = document.nodes.map((n) => n);
  for (const [nodeId, perMaterial] of rigid) {
    const at = nodeIndex.get(nodeId)!;
    const node = nodes[at]!;
    const primitives = [...perMaterial.values()].map(primitiveOf);
    const existing = node.mesh ? meshes.findIndex((m) => m.id === node.mesh) : -1;
    if (existing >= 0) meshes[existing] = { ...meshes[existing]!, primitives: [...meshes[existing]!.primitives, ...primitives] };
    else {
      const id = unique(nodeId, usedMeshes);
      meshes.push({ id, primitives });
      nodes[at] = { ...node, mesh: id };
    }
  }
  const skins: Skin[] = [...document.skins];
  const scenes: Scene[] = document.scenes ? document.scenes.map((sc) => sc) : [];
  if (skinned.size > 0) {
    const usedSkins = new Set(skins.map((s) => s.id));
    const usedNodes = new Set(nodes.map((n) => n.id));
    const skinId = unique("skinned", usedSkins);
    const joints = jointOrder.slice();
    skins.push({ id: skinId, joints, inverseBind: joints.map((j) => invert4(world.get(j)!) as unknown as Skin["inverseBind"][number]) });
    let group = 0;
    for (const [key, perMaterial] of skinned) {
      const members = key === "" ? [] : key.split("\u0000");
      const named = `skinned-${members.join("-") || "all"}`;
      const base = skinned.size === 1 ? "skinned" : named.length <= 60 ? named : `skinned-g${group}`;
      group++;
      const meshId = unique(base, usedMeshes), nodeId = unique(base, usedNodes);
      meshes.push({ id: meshId, primitives: [...perMaterial.values()].map(primitiveOf) });
      nodes.push({ id: nodeId, parent: null, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], mesh: meshId, skin: skinId });
      scenes.forEach((sc, k) => { if (members.includes(sc.id)) scenes[k] = { ...sc, nodes: [...sc.nodes, nodeId] }; });
    }
  }
  operation.report(1);
  return { ...document, nodes, solids: [], meshes, skins, ...(document.scenes ? { scenes } : {}) };
}
