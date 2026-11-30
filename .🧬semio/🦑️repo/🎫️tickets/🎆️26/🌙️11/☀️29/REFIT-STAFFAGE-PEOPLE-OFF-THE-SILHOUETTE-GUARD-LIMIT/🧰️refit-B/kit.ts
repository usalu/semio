/** 🧵️ The hand tools of lane REFIT-B: an asset document opened for a refit, the drawn shapes and body solids of a scale by id, the redraw of a shape as the loft of its body solid, and the note in a decision of a scale. Every refit of a person is a hand-written, idempotent file `people/<id>.ts` that uses these and nothing else.
 * @see ../../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🧰️finish/wheelchair.ts — the cure this lane repeats */
import { parseArgs } from "node:util";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { readDoc, writeDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { applyOps } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️silhouette/R2-HB/ops.ts";

export const VIEWS = ["elevation", "front", "plan"] as const;
export type View = (typeof VIEWS)[number];
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
const PAINT = ["id", "bone", "role", "z", "filled", "tone", "region", "regions", "material", "hatch", "penMm"] as const;

/** 📂️ One person opened for a refit: `shape`, `solid`, `loft`, `set`, `note` and `done`. */
export function open(id: string) {
  const { values } = parseArgs({ options: { out: { type: "string" } } });
  const read = readDoc(id);
  const asset = read.doc.asset;
  const shapes = (scale: number, view: View): any[] => asset.representations[String(scale)].geometry[view];
  const shape = (scale: number, view: View, name: string, bone?: string): any => {
    const hit = shapes(scale, view).filter((s) => s.id === name && (bone === undefined || s.bone === bone));
    if (hit.length !== 1) throw new Error(`${id} 1:${scale} ${view}: ${hit.length} shapes "${name}"`);
    return hit[0];
  };
  const solid = (scale: number, name: string): any => {
    const hit = (asset.volumes[String(scale)].body as any[]).filter((s) => s.id === name);
    if (hit.length !== 1) throw new Error(`${id} 1:${scale}: ${hit.length} body solids "${name}"`);
    return hit[0];
  };
  /** 🫧️ Draws shapes as the loft of their body solid (the same sections on the same bone) in the given views. A shape the view does not have yet is added with the paint of `add.like`, directly under it (`add.dz`, default -0.005, moves its z) and before it in the list. */
  const loft = (scale: number, views: readonly View[], name: string, from = name, add?: { like: string; dz?: number; set?: Record<string, unknown> }): void => {
    const body = solid(scale, from);
    if (body.kind !== "loft") throw new Error(`${id} 1:${scale}: body solid "${from}" is a ${body.kind}, not a loft`);
    for (const view of views) {
      const list = shapes(scale, view);
      let at = list.findIndex((s) => s.id === name);
      if (at < 0) {
        if (add === undefined) throw new Error(`${id} 1:${scale} ${view}: no shape "${name}"`);
        at = list.findIndex((s) => s.id === add.like);
        if (at < 0) throw new Error(`${id} 1:${scale} ${view}: no shape "${add.like}" to add "${name}" under`);
        const like = list[at];
        list.splice(at, 0, { ...Object.fromEntries(PAINT.filter((k) => like[k] !== undefined && k !== "hatch").map((k) => [k, like[k]])), id: name, z: r5(like.z + (add.dz ?? -0.005)), ...add.set });
      }
      const old = list[at];
      const next: any = { kind: "loft" };
      for (const k of PAINT) if (old[k] !== undefined) next[k] = old[k];
      next.bone = body.bone;
      next.sections = structuredClone(body.sections);
      if (body.weights !== undefined) next.weights = structuredClone(body.weights);
      list[at] = next;
    }
  };
  /** 🥢️ Draws shapes as the loft of a straight box of the body that runs along its bone (a tube, a leg, a rail): two sections at its ends with the half sizes of the box, squared off by the exponent. The guard then compares the true box instead of a stroke of its width that overshoots both ends by half that width. */
  const tube = (scale: number, views: readonly View[], name: string, from = name, exponent = 12): void => {
    const body = solid(scale, from);
    const turned = body.transform?.rotation !== undefined || body.transform?.scale !== undefined || body.repeat !== undefined;
    if (body.kind !== "box" || turned || !(body.size[0] > 4 * Math.max(body.size[1], body.size[2]))) throw new Error(`${id} 1:${scale}: body solid "${from}" is not a straight box along its bone`);
    const [cu, cv, cw] = body.transform?.translation ?? [0, 0, 0];
    const section = (u: number) => ({ at: [r5(u), cv, cw], rx: r5(body.size[2] / 2), ry: r5(body.size[1] / 2), exponent });
    for (const view of views) {
      const list = shapes(scale, view);
      const at = list.findIndex((s) => s.id === name);
      if (at < 0) throw new Error(`${id} 1:${scale} ${view}: no shape "${name}"`);
      const next: any = { kind: "loft" };
      for (const k of PAINT) if (list[at][k] !== undefined) next[k] = list[at][k];
      next.bone = body.bone;
      next.sections = [section(cu - body.size[0] / 2), section(cu + body.size[0] / 2)];
      list[at] = next;
    }
  };
  /** 💊️ Draws a shape as the loft of a capsule of the body (a rod, a tube, a grip): round sections on its axis, three on each end cap at 25, 50 and 75 degrees and one at each centre. A filled loft on the bone of a slender solid makes the guard compare the true capsule instead of a stroke of its width that overshoots both ends by half that width. A shape the view does not have yet is added under `like`. */
  const capsule = (scale: number, views: readonly View[], name: string, from = name, like?: string): void => {
    const body = solid(scale, from);
    if (body.kind !== "capsule" || body.transform !== undefined || body.repeat !== undefined || Object.keys(body).some((k) => ["ry0", "ry1", "ry", "squash"].includes(k))) throw new Error(`${id} 1:${scale}: body solid "${from}" is not a plain round capsule`);
    const [p0, p1, r0, r1] = [body.p0 as number[], body.p1 as number[], body.r0 as number, body.r1 as number];
    const length = Math.hypot(p1[0]! - p0[0]!, p1[1]! - p0[1]!, p1[2]! - p0[2]!);
    const d = p0.map((c, i) => (p1[i]! - c) / length);
    const section = (centre: number[], along: number, radius: number) => ({ at: centre.map((c, i) => r5(c + d[i]! * along)), rx: r5(radius), ry: r5(radius), exponent: 2 });
    const caps = [75, 50, 25].map((deg) => (deg * Math.PI) / 180);
    const sections = [...caps.map((a) => section(p0, -r0 * Math.sin(a), r0 * Math.cos(a))), section(p0, 0, r0), section(p1, 0, r1), ...caps.reverse().map((a) => section(p1, r1 * Math.sin(a), r1 * Math.cos(a)))];
    for (const view of views) {
      const list = shapes(scale, view);
      let at = list.findIndex((s) => s.id === name);
      if (at < 0) {
        const under = like === undefined ? -1 : list.findIndex((s) => s.id === like);
        if (under < 0) throw new Error(`${id} 1:${scale} ${view}: no shape "${name}"`);
        list.splice(under, 0, { ...Object.fromEntries(PAINT.filter((k) => list[under][k] !== undefined && k !== "hatch").map((k) => [k, list[under][k]])), id: name, z: r5(list[under].z - 0.005) });
        at = under;
      }
      const next: any = { kind: "loft" };
      for (const k of PAINT) if (list[at][k] !== undefined) next[k] = list[at][k];
      list[at] = { ...next, bone: body.bone, filled: true, sections };
    }
  };
  /** 🥚️ Draws a shape as the loft of an ellipsoid of the body (a heel of the hand, a buttock, an ear): seven elliptic sections across its first axis, at 0, 25, 50 and 75 degrees to both sides, turned with the ellipsoid. A shape the view does not have yet is added under `like`. */
  const ellipsoid = (scale: number, views: readonly View[], name: string, from = name, like?: string): void => {
    const body = solid(scale, from);
    if (body.kind !== "ellipsoid" || body.transform?.scale !== undefined || body.repeat !== undefined) throw new Error(`${id} 1:${scale}: body solid "${from}" is not a plain ellipsoid`);
    const [a, b, c] = body.radii as number[];
    const centre = (body.transform?.translation ?? [0, 0, 0]) as number[];
    const q = (body.transform?.rotation ?? [0, 0, 0, 1]) as number[];
    const turn = (v: number[]): number[] => { const [x, y, z, w] = q as [number, number, number, number]; const [tx, ty, tz] = [2 * (y * v[2]! - z * v[1]!), 2 * (z * v[0]! - x * v[2]!), 2 * (x * v[1]! - y * v[0]!)]; return [v[0]! + w * tx + (y * tz - z * ty), v[1]! + w * ty + (z * tx - x * tz), v[2]! + w * tz + (x * ty - y * tx)]; };
    const times = (p: number[], r: number[]): number[] => [p[3]! * r[0]! + p[0]! * r[3]! + p[1]! * r[2]! - p[2]! * r[1]!, p[3]! * r[1]! - p[0]! * r[2]! + p[1]! * r[3]! + p[2]! * r[0]!, p[3]! * r[2]! + p[0]! * r[1]! - p[1]! * r[0]! + p[2]! * r[3]!, p[3]! * r[3]! - p[0]! * r[0]! - p[1]! * r[1]! - p[2]! * r[2]!];
    const rotation = times(q, [0.5, 0.5, 0.5, 0.5]).map((n) => Math.round(n * 1e5) / 1e5);
    const sections = [-75, -50, -25, 0, 25, 50, 75].map((deg) => { const t = (deg * Math.PI) / 180; const along = turn([a! * Math.sin(t), 0, 0]); return { at: centre.map((n, i) => r5(n + along[i]!)), rx: r5(b! * Math.cos(t)), ry: r5(c! * Math.cos(t)), exponent: 2, rotation }; });
    place(scale, views, name, like, (old) => ({ ...old, bone: body.bone, kind: "loft", filled: true, sections }));
  };
  /** 🧩️ Replaces the shape `name` of the given views by what `make` returns for its paint; a shape the view does not have yet takes the paint of `like` and lies directly under it. */
  const place = (scale: number, views: readonly View[], name: string, like: string | undefined, make: (paint: Record<string, unknown>) => Record<string, unknown>): void => {
    for (const view of views) {
      const list = shapes(scale, view);
      let at = list.findIndex((s) => s.id === name);
      if (at < 0) {
        const under = like === undefined ? -1 : list.findIndex((s) => s.id === like);
        if (under < 0) throw new Error(`${id} 1:${scale} ${view}: no shape "${name}"${like === undefined ? "" : ` and no "${like}" to lay it under`}`);
        list.splice(under, 0, { ...Object.fromEntries(PAINT.filter((k) => list[under][k] !== undefined && k !== "hatch").map((k) => [k, list[under][k]])), id: name, z: r5(list[under].z - 0.005) });
        at = under;
      }
      const paint: Record<string, unknown> = {};
      for (const k of PAINT) if (list[at][k] !== undefined) paint[k] = list[at][k];
      list[at] = make(paint);
    }
  };
  /** 🧍️ Draws the shape `name` as the body solid `from`, whatever its kind: a loft as its loft, a round capsule and an ellipsoid as their lofts, a box square to its bone as the prism of its (u, w) rectangle over its depth along v, all in the frame of the bone (a straight slender one as the loft of its tube), an extrusion of a (u, v) profile along w as that prism (its lateral place taken from the prism the shape was, else from the lateral offsets of the bone chain), an extrusion of a (w, u) profile along v as that prism, in every view that draws `name`, or, for a new shape, in every view that draws `like`; a shape that only some views draw takes its paint from its own shape of another view and lies directly under `like` (over it with `over`). */
  const drawBody = (scale: number, name: string, from: string, like: string | undefined, over: boolean): void => {
    const s = solid(scale, from);
    const has = viewsOf(scale, name);
    const views = VIEWS.filter((view) => has.includes(view) || (like !== undefined && viewsOf(scale, like).includes(view)));
    const missing = views.filter((view) => !has.includes(view));
    if (has.length > 0 || over) {
      const own = has.length > 0 ? shape(scale, has[0]!, name) : undefined;
      for (const view of missing) {
        const list = shapes(scale, view);
        const at = list.findIndex((x) => x.id === like);
        const paint = own ?? list[at];
        list.splice(over ? at + 1 : at, 0, { ...Object.fromEntries(PAINT.filter((k) => paint[k] !== undefined && k !== "hatch").map((k) => [k, paint[k]])), id: name, z: r5(list[at].z + (over ? 0.005 : -0.005)), kind: "poly", points: [[0, 0], [1, 0], [0, 1]], closed: true });
      }
      missing.length = 0;
    }
    if (s.kind === "loft") loft(scale, views, name, from, like === undefined ? undefined : { like });
    else if (s.kind === "capsule") capsule(scale, views, name, from, like);
    else if (s.kind === "ellipsoid") ellipsoid(scale, views, name, from, like);
    else if (s.kind === "box" && s.slender === true) { place(scale, missing, name, like, (paint) => ({ ...paint, kind: "poly", points: [[0, 0], [1, 0], [0, 1]], closed: true })); tube(scale, views, name, from); }
    else if (s.kind === "box" && s.transform?.rotation === undefined && s.transform?.scale === undefined && s.repeat === undefined) {
      const [cu, cv, cw] = s.transform?.translation ?? [0, 0, 0];
      const [hu, hv, hw] = [s.size[0] / 2, s.size[1] / 2, s.size[2] / 2];
      place(scale, views, name, like, (paint) => ({ ...paint, bone: s.bone, kind: "poly", points: [[r5(cu - hu), r5(cw - hw)], [r5(cu + hu), r5(cw - hw)], [r5(cu + hu), r5(cw + hw)], [r5(cu - hu), r5(cw + hw)]], closed: true, solid: { kind: "extruded", sweep: "v", z0: r5(cv - hv), z1: r5(cv + hv) } }));
    }
    else if (s.kind === "extrude" && (s.plane === "xy" || s.plane === "zx") && Object.keys(s).every((k) => ["id", "kind", "bone", "material", "role", "tone", "profile", "plane", "from", "to", "weights", "slender"].includes(k))) {
      const weights = s.weights === undefined ? {} : { weights: structuredClone(s.weights) };
      const [low, high] = [Math.min(s.from, s.to), Math.max(s.from, s.to)];
      if (s.plane === "zx") place(scale, views, name, like, (paint) => ({ ...paint, bone: s.bone, kind: "poly", points: (s.profile as number[][]).map(([w, u]) => [u, w]), closed: true, solid: { kind: "extruded", sweep: "v", z0: r5(low), z1: r5(high), ...weights } }));
      else {
        let chain = 0;
        for (let bone = asset.rig.bones.find((b: any) => b.id === s.bone); bone !== undefined; bone = asset.rig.bones.find((b: any) => b.id === bone.parent)) chain += Number(bone.z ?? 0);
        for (const view of views) {
          const old = shapes(scale, view).find((x) => x.id === name)?.solid;
          const base = old?.kind === "extruded" && old.sweep === "w" && old.zTip === undefined ? (old.z0 + old.z1 - low - high) / 2 : chain;
          place(scale, [view], name, like, (paint) => ({ ...paint, bone: s.bone, kind: "poly", points: structuredClone(s.profile), closed: true, solid: { kind: "extruded", sweep: "w", z0: r5(base + low), z1: r5(base + high), ...weights } }));
        }
      }
    } else throw new Error(`${id} 1:${scale}: body solid "${from}" is a ${s.kind}${s.kind === "extrude" ? ` on the plane ${s.plane} or turned` : ""}: draw "${name}" by hand`);
  };
  /** 🧍️ `drawBody` that leaves the drawing untouched when the solid cannot be drawn. */
  const body = (scale: number, name: string, from = name, like?: string, over = false): void => {
    const before = VIEWS.map((view) => [...shapes(scale, view)]);
    try { drawBody(scale, name, from, like, over); } catch (error) { VIEWS.forEach((view, i) => { const list = shapes(scale, view); list.length = 0; list.push(...before[i]!); }); throw error; }
  };
  /** 🪨️ Draws the shape `name` as body solids themselves: the engine's `body` shape that names them in `of` (the union of what they cast, carried by the frames that pose them, in every view and pose). All solids are of one bone, which becomes the bone of the shape. It is drawn in every view that draws `name`; a view that lacks it and draws `like` gets it directly under `like` (over it with `over`), with the paint of its own shape of another view, else of `like`. */
  const bodyOf = (scale: number, name: string, of: readonly string[], like?: string, over = false): void => {
    const bones = new Set(of.map((one) => solid(scale, one).bone as string));
    if (bones.size !== 1) throw new Error(`${id} 1:${scale}: the solids of "${name}" lie on ${[...bones].join(", ")}; a body shape is the solids of one bone`);
    const has = viewsOf(scale, name);
    const views = VIEWS.filter((view) => has.includes(view) || (like !== undefined && viewsOf(scale, like).includes(view)));
    if (views.length === 0) throw new Error(`${id} 1:${scale}: no view draws "${name}"${like === undefined ? "" : ` or "${like}"`}`);
    const own = has.length > 0 ? shape(scale, has[0]!, name) : undefined;
    for (const view of views) {
      const list = shapes(scale, view);
      let at = list.findIndex((x) => x.id === name);
      if (at < 0) {
        const beside = list.findIndex((x) => x.id === like);
        const paint = own ?? list[beside];
        at = over ? beside + 1 : beside;
        list.splice(at, 0, { ...Object.fromEntries(PAINT.filter((k) => paint[k] !== undefined && k !== "hatch").map((k) => [k, paint[k]])), id: name, z: r5(list[beside].z + (over ? 0.005 : -0.005)) });
      }
      const next: any = { kind: "body" };
      for (const k of PAINT) if (list[at][k] !== undefined) next[k] = list[at][k];
      list[at] = { ...next, bone: [...bones][0], filled: true, of: [...of] };
    }
  };
  /** 📦️ Draws shapes as a box of the body that stands square in the frame of its bone: its (u, v) rectangle swept over its lateral span (stated from the lateral rest offset of the bone chain), the same prism in every given view. */
  const box = (scale: number, views: readonly View[], name: string, from = name): void => {
    const body = solid(scale, from);
    if (body.kind !== "box" || body.transform?.rotation !== undefined || body.transform?.scale !== undefined || body.repeat !== undefined) throw new Error(`${id} 1:${scale}: body solid "${from}" is not a square box`);
    const [cu, cv, cw] = body.transform?.translation ?? [0, 0, 0];
    const [hu, hv, hw] = [body.size[0] / 2, body.size[1] / 2, body.size[2] / 2];
    let base = 0;
    for (let bone = asset.rig.bones.find((b: any) => b.id === body.bone); bone !== undefined; bone = asset.rig.bones.find((b: any) => b.id === bone.parent)) base += Number(bone.z ?? 0);
    for (const view of views) {
      const list = shapes(scale, view);
      const at = list.findIndex((s) => s.id === name);
      if (at < 0) throw new Error(`${id} 1:${scale} ${view}: no shape "${name}"`);
      const next: any = {};
      for (const k of PAINT) if (list[at][k] !== undefined) next[k] = list[at][k];
      list[at] = { ...next, bone: body.bone, kind: "poly", points: [[r5(cu - hu), r5(cv - hv)], [r5(cu + hu), r5(cv - hv)], [r5(cu + hu), r5(cv + hv)], [r5(cu - hu), r5(cv + hv)]], closed: true, solid: { kind: "extruded", sweep: "w", z0: r5(base + cw - hw), z1: r5(base + cw + hw) } };
    }
  };
  /** ✏️ Sets fields of one shape. */
  const set = (scale: number, view: View, name: string, fields: Record<string, unknown>): void => void Object.assign(shape(scale, view, name), fields);
  /** 🗑️ Removes one shape. */
  const remove = (scale: number, views: View | readonly View[], ...names: string[]): void => {
    for (const view of typeof views === "string" ? [views] : views) for (const name of names) {
      const list = shapes(scale, view);
      const at = list.findIndex((s) => s.id === name);
      if (at >= 0) list.splice(at, 1);
    }
  };
  /** 🔁️ `loft` for several shapes of the same name as their solids. */
  const lofts = (scale: number, views: readonly View[], ...names: string[]): void => names.forEach((name) => loft(scale, views, name));
  /** 🔎️ The views of a scale that draw a shape of this id. */
  const viewsOf = (scale: number, name: string): View[] => VIEWS.filter((view) => shapes(scale, view).some((s) => s.id === name));
  /** 📝️ Appends a sentence to a decision of a scale, once, in both languages. */
  const note = (scale: number, key: string, en: string, de: string): void => {
    const decisions = asset.representations[String(scale)].decisions;
    if (!decisions[key].en.includes(en)) decisions[key] = { en: `${decisions[key].en} ${en}`, de: `${decisions[key].de} ${de}` };
  };
  /** 🖋️ Applies the outlines `outline.sh` wrote for this person (`people/<id>.ops.json`: a merged shape redrawn as the outline of its body solids). */
  const outlines = (): void => {
    const file = join(import.meta.dir, "people", `${id}.ops.json`);
    if (!existsSync(file)) throw new Error(`${id}: no ${file}, run outline.sh first`);
    applyOps(asset, JSON.parse(readFileSync(file, "utf8")));
  };
  const done = (): void => console.log(writeDoc(read, values.out) ? `written ${values.out}` : "unchanged");
  return { asset, shapes, shape, solid, loft, lofts, viewsOf, tube, box, capsule, ellipsoid, body, bodyOf, set, remove, note, outlines, done };
}
