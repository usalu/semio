/** 🧷️ The ops of lane REFIT-D: those of lane A (`../🧰️refit-A/ops.ts`) and two more that the op lists of lane C use.
 * - `{ "op": "prism", scale, solid, id?, like?, views?, dz?, z? }`: the drawn shape `id` (default: the id of the solid) becomes the body solid itself in every named view, for a solid no loft states: a box square to its bone as the prism of its (u, w) rectangle over its depth along v, an extrusion of a (w, u) profile along v or of a (u, v) profile along w as that prism (the drawing of `unbody.ts` of lane C); new shapes as for `loft`.
 * - `loft` with `split: n`: a ribbon whose sections turn against each other (a strap) is drawn with n - 1 sections between every two of the solid, each the ring the skin of the solid has there (the rings of the two sections blended point by point: its long axis and length, its short axis square to it), because a `loft` shape fills the hull of every two consecutive sections and the hull of two flat sections that turn is wider than the skin between them.
 * - `loft` also states a `slender` capsule (a tube the guard otherwise compares as a stroke with extended ends) by the sections of its two spheres.
 * - `{ "op": "centre", scale, solid, id?, views? }`: the open stroke `id` (default: the id of the solid) that draws a slender loft (a strap, a cord) runs along the centre line of that solid in every named view: its points become the centres of the sections of the solid, placed by the map the view gives the points of the shape in the presentation pose. The guard compares a slender solid as a stroke of the drawn width along its centre line, so a stroke beside that line is a distance by construction.
 * - `{ "op": "dimensions", set }`: the stated dimensions of the asset (`widthM`, `heightM`, `depthM`).
 * @see ../🧰️refit-A/ops.ts
 * @see ../🧰️refit-C/unbody.ts */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { VIEWS, applyOp as applyA, sectionsOf } from "../🧰️refit-A/ops.ts";

const PAINT = ["role", "z", "filled", "tone", "region", "regions", "material", "hatch", "penMm"];
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
const r6 = (n: number): number => Math.round(n * 1e6) / 1e6;

type V = [number, number, number];
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const axesOf = ([qx, qy, qz, qw]: number[]): [V, V] => [[1 - 2 * (qy! * qy! + qz! * qz!), 2 * (qx! * qy! + qz! * qw!), 2 * (qx! * qz! - qy! * qw!)], [2 * (qx! * qy! - qz! * qw!), 1 - 2 * (qx! * qx! + qz! * qz!), 2 * (qy! * qz! + qx! * qw!)]];
const quaternionOf = (x: V, y: V): number[] => {
  const t = cross(x, y);
  const [m00, m10, m20, m01, m11, m21, m02, m12, m22] = [x[0], x[1], x[2], y[0], y[1], y[2], t[0], t[1], t[2]];
  const trace = m00 + m11 + m22;
  let q: number[];
  if (trace > 0) { const k = 2 * Math.sqrt(trace + 1); q = [(m21 - m12) / k, (m02 - m20) / k, (m10 - m01) / k, k / 4]; }
  else if (m00 > m11 && m00 > m22) { const k = 2 * Math.sqrt(1 + m00 - m11 - m22); q = [k / 4, (m01 + m10) / k, (m02 + m20) / k, (m21 - m12) / k]; }
  else if (m11 > m22) { const k = 2 * Math.sqrt(1 + m11 - m00 - m22); q = [(m01 + m10) / k, k / 4, (m12 + m21) / k, (m02 - m20) / k]; }
  else { const k = 2 * Math.sqrt(1 + m22 - m00 - m11); q = [(m02 + m20) / k, (m12 + m21) / k, k / 4, (m10 - m01) / k]; }
  return q.map(r6);
};

/** 🪢️ The sections of a ribbon with `parts - 1` sections between every two: each the ring the skin has there, the two rings blended point by point. */
export function splitSections(sections: readonly any[], parts: number): any[] {
  const out: any[] = [];
  sections.forEach((a, i) => {
    out.push(structuredClone(a));
    const b = sections[i + 1];
    if (b === undefined) return;
    if (a.rotation === undefined || b.rotation === undefined || (a.exponent ?? 2) !== (b.exponent ?? 2)) throw new Error("split needs sections that name their plane and share an exponent");
    const [[ax, ay], [bx, by]] = [axesOf(a.rotation), axesOf(b.rotation)];
    for (let k = 1; k < parts; k++) {
      const t = k / parts;
      const blend = (p: V, pr: number, q: V, qr: number): V => [0, 1, 2].map((c) => (1 - t) * pr * p[c]! + t * qr * q[c]!) as V;
      const [X, Y] = [blend(ax, a.rx, bx, b.rx), blend(ay, a.ry, by, b.ry)];
      const rx = Math.hypot(...X);
      const x = X.map((c) => c / rx) as V;
      const along = X[0] * Y[0] / rx + X[1] * Y[1] / rx + X[2] * Y[2] / rx;
      const Yp = Y.map((c, j) => c - along * x[j]!) as V;
      const ry = Math.hypot(...Yp);
      if (!(rx > 1e-9 && ry > 1e-9)) throw new Error("split: a blended ring has no plane");
      const y = Yp.map((c) => c / ry) as V;
      out.push({ ...structuredClone(a), at: [0, 1, 2].map((c) => r6((1 - t) * a.at[c] + t * b.at[c])), rx: r6(rx), ry: r6(ry), rotation: quaternionOf(x, y) });
    }
  });
  return out;
}

/** 📦️ The prism that states a box square to its bone or a plain extrusion, as the geometry fields of a drawn shape. */
export function prismOf(asset: any, s: any): Record<string, unknown> {
  const chainZ = (boneId: string): number => {
    let sum = 0;
    for (let bone = asset.rig.bones.find((b: any) => b.id === boneId); bone !== undefined; bone = asset.rig.bones.find((b: any) => b.id === bone.parent)) sum += Number(bone.z ?? 0);
    return sum;
  };
  if (s.kind === "box" && s.slender !== true && s.transform?.rotation === undefined && s.transform?.scale === undefined && s.repeat === undefined) {
    const [cu, cv, cw] = s.transform?.translation ?? [0, 0, 0];
    const [hu, hv, hw] = [s.size[0] / 2, s.size[1] / 2, s.size[2] / 2];
    return { kind: "poly", points: [[r5(cu - hu), r5(cw - hw)], [r5(cu + hu), r5(cw - hw)], [r5(cu + hu), r5(cw + hw)], [r5(cu - hu), r5(cw + hw)]], closed: true, solid: { kind: "extruded", sweep: "v", z0: r5(cv - hv), z1: r5(cv + hv) } };
  }
  if (s.kind === "extrude" && (s.plane === "xy" || s.plane === "zx") && Object.keys(s).every((k) => ["id", "kind", "bone", "material", "role", "tone", "profile", "plane", "from", "to", "weights", "slender"].includes(k))) {
    const weights = s.weights === undefined ? {} : { weights: structuredClone(s.weights) };
    const [low, high] = [Math.min(s.from, s.to), Math.max(s.from, s.to)];
    if (s.plane === "zx") return { kind: "poly", points: (s.profile as number[][]).map(([w, u]) => [u, w]), closed: true, solid: { kind: "extruded", sweep: "v", z0: r5(low), z1: r5(high), ...weights } };
    const base = chainZ(s.bone);
    return { kind: "poly", points: structuredClone(s.profile), closed: true, solid: { kind: "extruded", sweep: "w", z0: r5(base + low), z1: r5(base + high), ...weights } };
  }
  throw new Error(`"${s.id}" (${s.kind}) is neither a box square to its bone nor a plain extrusion`);
}

/** 🧷️ Applies one op. */
export function applyOp(asset: any, o: any): string {
  if (o.op === "centre") {
    const solid = (asset.volumes[o.scale].body as any[]).find((b) => b.id === o.solid);
    if (solid === undefined) throw new Error(`no body solid "${o.solid}" at 1:${o.scale}`);
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(o.scale) } } as never) as any;
    const f = state.bones[solid.bone].frame as Record<"o" | "u" | "v" | "w", Record<"x" | "y" | "z", number>>;
    const centres = (sectionsOf({ ...solid, slender: undefined, capStart: undefined, capEnd: undefined, kind: solid.kind }) as any[]).map((section) => section.at as number[]);
    const did: string[] = [];
    for (const view of o.views ?? VIEWS) {
      const shape = (asset.representations[o.scale].geometry[view] as any[]).find((q) => q.id === (o.id ?? o.solid) && q.bone === solid.bone);
      const placed = (state.shapes[view] as any[]).find((e) => e.shape.id === shape?.id && e.shape.bone === solid.bone);
      if (shape?.kind !== "poly" || shape.filled !== false || placed?.rings.length !== 1 || placed.rings[0].length !== shape.points.length) throw new Error(`1:${o.scale} ${view} draws no open stroke "${o.id ?? o.solid}" whose points are placed one by one`);
      const [P, Q] = [shape.points as number[][], placed.rings[0] as { x: number; y: number }[]];
      const n = P.length;
      const [mx, my, qx, qy] = [P.reduce((t, p) => t + p[0]!, 0) / n, P.reduce((t, p) => t + p[1]!, 0) / n, Q.reduce((t, q) => t + q.x, 0) / n, Q.reduce((t, q) => t + q.y, 0) / n];
      let [sxx, sxy, syy, xX, yX, xY, yY] = [0, 0, 0, 0, 0, 0, 0];
      P.forEach((p, i) => { const [dx, dy, ex, ey] = [p[0]! - mx, p[1]! - my, Q[i]!.x - qx, Q[i]!.y - qy]; sxx += dx * dx; sxy += dx * dy; syy += dy * dy; xX += dx * ex; yX += dy * ex; xY += dx * ey; yY += dy * ey; });
      const det = sxx * syy - sxy * sxy;
      if (!(Math.abs(det) > 1e-12)) throw new Error(`1:${o.scale} ${view} "${shape.id}": its points lie on one line, no map`);
      const [a, b, c, d] = [(xX * syy - yX * sxy) / det, (yX * sxx - xX * sxy) / det, (xY * syy - yY * sxy) / det, (yY * sxx - xY * sxy) / det];
      const miss = Math.max(...P.map((p, i) => Math.hypot(qx + a * (p[0]! - mx) + b * (p[1]! - my) - Q[i]!.x, qy + c * (p[0]! - mx) + d * (p[1]! - my) - Q[i]!.y)));
      if (!(miss < 1e-5)) throw new Error(`1:${o.scale} ${view} "${shape.id}": the view places its points by no affine map (${(miss * 1000).toFixed(2)} mm off)`);
      const inverse = a * d - b * c;
      const before = JSON.stringify(shape.points);
      shape.points = centres.map((at) => {
        const world = (["x", "y", "z"] as const).map((k) => f.o[k] + at[0]! * f.u[k] + at[1]! * f.v[k] + at[2]! * f.w[k]);
        const t = project(view as never, world[0]!, world[1]!, world[2]!) as { x: number; y: number };
        const [ex, ey] = [t.x - qx, t.y - qy];
        return [r5(mx + (d * ex - b * ey) / inverse), r5(my + (a * ey - c * ex) / inverse)];
      });
      did.push(`${view} ${before === JSON.stringify(shape.points) ? "same" : `${n} -> ${shape.points.length} points`}`);
    }
    return `centre 1:${o.scale} ${o.id ?? o.solid} <- ${solid.kind} ${solid.id}@${solid.bone}: ${did.join(", ")}`;
  }
  if (o.op === "dimensions") {
    Object.assign(asset.dimensions, o.set);
    return `dimensions ${JSON.stringify(o.set)}`;
  }
  if (o.op === "loft") {
    const slender = (asset.volumes[o.scale].body as any[]).find((b) => b.id === o.solid && b.kind === "capsule" && b.slender === true);
    if (slender !== undefined) delete slender.slender;
    try {
      const did = applyA(asset, o);
      if (o.split === undefined) return did;
      for (const view of o.views ?? VIEWS) {
        const shape = (asset.representations[o.scale].geometry[view] as any[]).find((q) => q.id === (o.id ?? o.solid) && q.kind === "loft");
        shape.sections = splitSections(shape.sections, o.split);
      }
      return `${did}; every span in ${o.split}`;
    } finally {
      if (slender !== undefined) slender.slender = true;
    }
  }
  if (o.op !== "prism") return applyA(asset, o);
  const solid = (asset.volumes[o.scale].body as any[]).find((b) => b.id === o.solid && (o.bone === undefined || b.bone === o.bone));
  if (solid === undefined) throw new Error(`no body solid "${o.solid}" at 1:${o.scale}`);
  const geometry = prismOf(asset, solid);
  const id = o.id ?? o.solid;
  const did: string[] = [];
  const pick = (view: string, name: string): any => (asset.representations[o.scale].geometry[view] as any[]).find((s) => s.id === name);
  for (const view of o.views ?? VIEWS) {
    const list = asset.representations[o.scale].geometry[view] as any[];
    const at = list.findIndex((s) => s.id === id);
    const like = at >= 0 ? list[at] : (pick(view, o.like ?? id) ?? VIEWS.map((other) => pick(other, o.like ?? id)).find((s) => s !== undefined));
    if (like === undefined) throw new Error(`1:${o.scale} ${view} draws no "${id}" and no "${o.like}" to paint it like`);
    const shape: any = { id, bone: solid.bone };
    for (const k of PAINT) if (like[k] !== undefined) shape[k] = like[k];
    shape.filled = true;
    if (at < 0 && like.material !== solid.material) { shape.material = solid.material; shape.tone = solid.tone; delete shape.hatch; }
    if (at < 0) {
      if (o.z?.[view] === undefined && pick(view, o.like ?? id) === undefined) throw new Error(`1:${o.scale} ${view} draws no "${o.like}": give the new "${id}" its z there`);
      shape.z = o.z?.[view] ?? r6(like.z + (o.dz ?? -0.0005));
    } else if (o.z?.[view] !== undefined) shape.z = o.z[view];
    Object.assign(shape, structuredClone(geometry));
    if (at >= 0) { list[at] = shape; did.push(`${view} was ${like.kind}${like.solid ? `/${like.solid.kind}` : ""}@${like.bone}`); }
    else { const after = list.findIndex((s) => s.id === o.like); list.splice(after < 0 ? list.length : after + 1, 0, shape); did.push(`${view} new z ${shape.z}`); }
  }
  return `prism 1:${o.scale} ${id} <- ${solid.kind} ${solid.id}@${solid.bone}: ${did.join(", ")}`;
}
