/** 📏️ Feature edges of resolved meshes: boundary and non-manifold edges plus edges whose adjacent face normals differ by more than the angle, found on vertices welded by position and skin binding so smooth seams never show.
 * One `lines` primitive per source triangle primitive is appended to its mesh, with the source material unless a material (or a function of the source primitive that names one) is given, and with the joints and weights of skinned sources. With `shareVertices` the line indices refer directly to their triangle vertex arrays.
 * With `options.seams` the parts of edges where a flush surface of one look runs on are left out (see `./🧵️seams/🟦️.ts`).
 * A source primitive with `solids` gives its lines `solids` too: an edge belongs to the solid of the first triangle that uses it (an edge shared by two solids is kept once, under the earlier one); solids without edges get no range.
 * @see ../🧬️schema/🟦️.ts */
import type { Mesh, ModelDocument, Operation, Primitive, PrimitiveSolid, Slug } from "../🧬️schema/🟦️.ts";
import { cross, dot, length, normalize, sub, type V3 } from "../🧮️math/🟦️.ts";
import { Pace, silentOperation } from "../⏱️operation/🟦️.ts";
import * as portable from "../🧮️math/🎯️portable/🟦️.ts";
import { selectScene } from "../🎞️scenes/🟦️.ts";
import { SeamIndex, type SeamLookOf, type Spans } from "./🧵️seams/🟦️.ts";

export { SEAM_TOLERANCE, type SeamLook, type SeamLookOf } from "./🧵️seams/🟦️.ts";

const QUANTUM = 1e8;

/** 🔆️ Adds feature `lines` primitives; the input is not modified. With `options.scene` only that scene's meshes are processed and the result is that single-scene document (`selectScene`). Rejects with `CancelledError` when cancelled: checked between meshes, between primitives and every few thousand vertices, triangles and edges inside one primitive. */
export async function featureEdges(source: ModelDocument, angleRad: number, options: { readonly material?: Slug | ((source: Primitive) => Slug); readonly scene?: Slug; readonly shareVertices?: boolean; readonly seams?: SeamLookOf } = {}, operation: Operation = silentOperation): Promise<ModelDocument> {
  const document = options.scene === undefined ? source : selectScene(source, options.scene);
  const pace = new Pace(operation);
  const meshes: Mesh[] = [];
  const seams = options.seams === undefined ? undefined : new SeamIndex(document, options.seams, pace);
  let clock = Date.now();
  for (let m = 0; m < document.meshes.length; m++) {
    pace.step(m / document.meshes.length);
    const mesh = document.meshes[m]!;
    const lines: Primitive[] = [];
    for (const primitive of mesh.primitives) {
      if (Date.now() - clock > 16) {
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        clock = Date.now();
      }
      pace.check();
      if (primitive.mode !== "triangles" || primitive.shell === true) continue;
      const line = linesOf(primitive, angleRad, options.material, options.shareVertices === true, pace, seams === undefined ? undefined : (from, to, faces) => seams.linesOf(mesh, primitive, from, to, faces));
      if (line) lines.push(line);
    }
    meshes.push(lines.length ? { ...mesh, primitives: [...mesh.primitives, ...lines] } : mesh);
  }
  pace.step(1);
  return { ...document, meshes };
}

function bindingKey(joints: readonly number[], weights: readonly number[], start: number): string {
  if (weights[start] === 1 && weights[start + 1] === 0 && weights[start + 2] === 0 && weights[start + 3] === 0) return `/${joints[start]}:1`;
  const active = new Map<number, number>();
  for (let i = start; i < start + 4; i++) {
    const weight = weights[i]!;
    if (weight !== 0) active.set(joints[i]!, (active.get(joints[i]!) ?? 0) + weight);
  }
  return `/${[...active].sort(([a], [b]) => a - b).map(([joint, weight]) => `${joint}:${weight}`).join(",")}`;
}

/** 🧲️ The first vertex of every vertex's weld class (same quantized position and skin binding), by sorting the vertices instead of keying a string per vertex: eight bytes per vertex of live memory instead of a string and a map entry. */
function weldGroups(primitive: Primitive, pace: Pace): Int32Array {
  const p = primitive.positions, count = p.length / 3;
  const quantized = new Float64Array(count * 3);
  const bindings = new Int32Array(count);
  const known = new Map<string, number>();
  for (let i = 0; i < count; i++) {
    pace.tick();
    for (let k = 0; k < 3; k++) quantized[i * 3 + k] = Math.round(p[i * 3 + k]! * QUANTUM);
    if (primitive.joints && primitive.weights) {
      const key = bindingKey(primitive.joints, primitive.weights, i * 4);
      bindings[i] = known.get(key) ?? known.set(key, known.size).size - 1;
    }
  }
  const same = (i: number, j: number): boolean => bindings[i] === bindings[j] && quantized[i * 3] === quantized[j * 3] && quantized[i * 3 + 1] === quantized[j * 3 + 1] && quantized[i * 3 + 2] === quantized[j * 3 + 2];
  const order = Int32Array.from({ length: count }, (_, i) => i).sort((i, j) => quantized[i * 3]! - quantized[j * 3]! || quantized[i * 3 + 1]! - quantized[j * 3 + 1]! || quantized[i * 3 + 2]! - quantized[j * 3 + 2]! || bindings[i]! - bindings[j]! || i - j);
  const group = new Int32Array(count);
  let first = 0;
  for (let k = 0; k < count; k++) {
    pace.tick();
    const i = order[k]!;
    if (k === 0 || !same(order[k - 1]!, i)) first = i;
    group[i] = first;
  }
  return group;
}

type Kept = (from: V3, to: V3, faces: readonly (readonly [V3, V3, V3])[]) => Spans | undefined;

function linesOf(primitive: Primitive, angleRad: number, material: Slug | ((source: Primitive) => Slug) | undefined, shareVertices: boolean, pace: Pace, kept?: Kept): Primitive | null {
  const p = primitive.positions;
  const group = weldGroups(primitive, pace);
  const count = p.length / 3;
  const at = (i: number): V3 => [p[i * 3]!, p[i * 3 + 1]!, p[i * 3 + 2]!];
  const slotOf = new Map<number, number>();
  const ea: number[] = [], eb: number[] = [], owner: number[] = [], uses: number[] = [], first: number[] = [], second: number[] = [];
  const beside: number[][] = [];
  const ranges = primitive.solids ?? [];
  let range = 0;
  for (let t = 0; t < primitive.indices.length; t += 3) {
    pace.tick();
    const [a, b, c] = [primitive.indices[t]!, primitive.indices[t + 1]!, primitive.indices[t + 2]!];
    const n = cross(sub(at(b), at(a)), sub(at(c), at(a)));
    if (length(n) < 1e-18) continue;
    const unit = normalize(n);
    while (range < ranges.length - 1 && t >= ranges[range]!.first + ranges[range]!.count) range++;
    for (const [u, v] of [[a, b], [b, c], [c, a]] as const) {
      const gu = group[u]!, gv = group[v]!;
      if (gu === gv) continue;
      const key = gu < gv ? gu * count + gv : gv * count + gu;
      let slot = slotOf.get(key);
      if (slot === undefined) {
        slot = ea.length;
        slotOf.set(key, slot);
        ea.push(gu);
        eb.push(gv);
        owner.push(range);
        uses.push(0);
        first.push(0, 0, 0);
        second.push(0, 0, 0);
        if (kept !== undefined) beside.push([]);
      }
      if (kept !== undefined) beside[slot]!.push(t);
      if (uses[slot]! < 2) {
        const into = uses[slot] === 0 ? first : second;
        into[slot * 3] = unit[0];
        into[slot * 3 + 1] = unit[1];
        into[slot * 3 + 2] = unit[2];
      }
      uses[slot]!++;
    }
  }
  const positions: number[] = [], indices: number[] = [], joints: number[] = [], weights: number[] = [], solids: PrimitiveSolid[] = [];
  const cos = portable.cos(angleRad);
  const corner = (t: number, k: number): V3 => at(primitive.indices[t + k]!);
  const edges: { readonly a: number; readonly b: number; readonly owner: number; readonly spans: Spans | undefined }[] = [];
  for (let slot = 0; slot < ea.length; slot++) {
    pace.tick();
    const a = ea[slot]!, b = eb[slot]!;
    const sharp = uses[slot] !== 2 || dot([first[slot * 3]!, first[slot * 3 + 1]!, first[slot * 3 + 2]!], [second[slot * 3]!, second[slot * 3 + 1]!, second[slot * 3 + 2]!]) < cos - 1e-12;
    if (!sharp) continue;
    const spans = kept?.(at(a), at(b), beside[slot]!.map((t) => [corner(t, 0), corner(t, 1), corner(t, 2)] as const));
    if (spans !== undefined && spans.length === 0) continue;
    edges.push({ a, b, owner: owner[slot]!, spans: spans === undefined || (spans.length === 1 && spans[0]![0] < 1e-9 && spans[0]![1] > 1 - 1e-9) ? undefined : spans });
  }
  const shared = shareVertices && edges.every((e) => e.spans === undefined);
  const WHOLE: Spans = [[0, 1]];
  for (const e of edges) {
    pace.tick();
    const pieces = e.spans ?? WHOLE;
    if (ranges.length > 0) {
      const id = ranges[e.owner]!.id, last = solids[solids.length - 1];
      if (last && last.id === id) solids[solids.length - 1] = { id, first: last.first, count: last.count + 2 * pieces.length };
      else solids.push({ id, first: indices.length, count: 2 * pieces.length });
    }
    if (shared) {
      indices.push(e.a, e.b);
      continue;
    }
    for (const piece of pieces) {
      for (const t of piece) {
        const near = t < 0.5 ? e.a : e.b;
        indices.push(positions.length / 3);
        for (let k = 0; k < 3; k++) positions.push(t <= 0 ? p[e.a * 3 + k]! : t >= 1 ? p[e.b * 3 + k]! : p[e.a * 3 + k]! + (p[e.b * 3 + k]! - p[e.a * 3 + k]!) * t);
        if (primitive.joints && primitive.weights) {
          joints.push(...primitive.joints.slice(near * 4, near * 4 + 4));
          weights.push(...primitive.weights.slice(near * 4, near * 4 + 4));
        }
      }
    }
  }
  if (indices.length === 0) return null;
  return {
    mode: "lines", material: typeof material === "function" ? material(primitive) : (material ?? primitive.material),
    positions: shared ? primitive.positions : positions, indices,
    ...(primitive.joints && primitive.weights ? { joints: shared ? primitive.joints : joints, weights: shared ? primitive.weights : weights } : {}),
    ...(ranges.length > 0 ? { solids } : {}),
  };
}
