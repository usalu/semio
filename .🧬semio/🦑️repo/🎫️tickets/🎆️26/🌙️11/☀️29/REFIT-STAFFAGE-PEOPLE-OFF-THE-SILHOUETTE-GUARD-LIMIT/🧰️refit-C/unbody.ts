/** 🧩️ Every `body` shape of a person redrawn as its body solids one by one, so the person draws no `body` shape and stays under the presentation-pose rule of `🧊️catalog-silhouette` (an asset that draws a `body` shape is held to the gate in every pose, which lane REFIT-B did not prove): unbody.ts <id|file.json> [--out file] replaces each `body` shape, in every scale and view, by one shape per solid of its `of`, in the same place of the depth order and with the paint of the `body` shape:
 * - a `loft`, an `ellipsoid` and a plain `capsule` as the `loft` shape of their sections (`sectionsOf` of lane A), the same in the three views;
 * - a box square to its bone as the prism of its (u, w) rectangle over its depth along v, an extrusion of a (w, u) profile along v and of a (u, v) profile along w as that prism (the drawing of `kit.ts` of lane B);
 * - any other solid (a turned extrusion, a repeated loft) as the plate of its outline in the presentation pose (`trace` of lane A).
 * The solid of the id of the `body` shape keeps that id and depth; the others take the id of their solid (prefixed with the id of the shape where another shape of the scale has it) just below.
 * @see ../🧰️refit-A/ops.ts — `sectionsOf` and `trace`
 * @see ../🧰️refit-B/kit.ts — `bodyOf`, which drew the `body` shapes, and the prisms */
import { parseArgs } from "node:util";
import { readDoc, writeDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { VIEWS, applyOp, sectionsOf } from "../🧰️refit-A/ops.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { out: { type: "string" } } });
const read = readDoc(positionals[0]!);
const asset = read.doc.asset;
const PAINT = ["role", "filled", "tone", "region", "regions", "material", "hatch", "penMm"];
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
const r6 = (n: number): number => Math.round(n * 1e6) / 1e6;
const chainZ = (boneId: string): number => {
  let sum = 0;
  for (let bone = asset.rig.bones.find((b: any) => b.id === boneId); bone !== undefined; bone = asset.rig.bones.find((b: any) => b.id === bone.parent)) sum += Number(bone.z ?? 0);
  return sum;
};
const drawn = (s: any): Record<string, unknown> | undefined => {
  try {
    const shape: any = { kind: "loft", sections: sectionsOf(s) };
    if (s.weights !== undefined) shape.weights = structuredClone(s.weights);
    return shape;
  } catch { /* no loft states it */ }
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
  return undefined;
};
let count = 0;
for (const [scale, representation] of Object.entries(asset.representations) as [string, any][]) {
  if (representation.status !== "authored") continue;
  const solids = new Map<string, any>((asset.volumes[scale].body as any[]).map((s) => [s.id, s]));
  const taken = new Set<string>(VIEWS.flatMap((view) => (representation.geometry[view] as any[]).filter((s) => s.kind !== "body").map((s) => s.id as string)));
  const bodies = new Set<string>(VIEWS.flatMap((view) => (representation.geometry[view] as any[]).filter((s) => s.kind === "body").map((s) => s.id as string)));
  for (const view of VIEWS) {
    const list = representation.geometry[view] as any[];
    for (const body of list.filter((s) => s.kind === "body")) {
      const names = (body.of as string[]).map((of) => (of === body.id ? of : taken.has(of) || bodies.has(of) ? `${body.id}-${of}` : of));
      const traced: [string, string, number][] = [];
      const made: any[] = [];
      let below = 0;
      (body.of as string[]).forEach((of, k) => {
        const s = solids.get(of);
        if (s === undefined) throw new Error(`1:${scale} ${view} "${body.id}" names no body solid "${of}"`);
        const z = of === body.id ? body.z : r6(body.z - 0.0001 * ++below);
        const shape = drawn(s);
        if (shape === undefined) { traced.push([of, names[k]!, z]); return; }
        const next: any = { id: names[k], bone: s.bone, z };
        for (const key of PAINT) if (body[key] !== undefined) next[key] = body[key];
        made.push({ ...next, filled: true, ...shape });
      });
      for (const [of, name, z] of traced) console.log(applyOp(asset, { op: "trace", scale, view, solids: [of], id: name === body.id ? `${body.id}-plate` : name, like: body.id, z }));
      const at = list.indexOf(body);
      list.splice(at, 1, ...made.sort((a, b) => a.z - b.z));
      for (const [, name] of traced) if (name === body.id) list.find((s) => s.id === `${body.id}-plate`).id = body.id;
      count++;
      console.log(`1:${scale} ${view} ${body.id}: ${made.length} shapes of their solids${traced.length > 0 ? `, ${traced.length} plates (${traced.map(([of]) => of).join(", ")})` : ""}`);
    }
  }
}
console.log(`${asset.id}: ${count} body shapes redrawn`);
if (values.out !== undefined) console.log(writeDoc(read, values.out) ? `written ${values.out}` : "unchanged");
