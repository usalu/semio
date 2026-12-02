/** 🧰️ The bench of the futuristic atelier (worker b): the hand tools every futuristic rendition of the roll-out is drawn and modelled with, at every scale, in rest-pose metres.
 * A `Sheet` is one scale of one asset: its three drawings (`plate`, `strip`, `pane`, `seam`, `ring`, `disc`) and its body (`side`, `front`, `top`, `bound`, `block`, `strut`, `turned`).
 * A part that turns out of the planes of the drawing is written once and stands in the three views and in the body: `prism` (a profile of the bone plane pushed across) and `lathe` (a half profile turned about the bone, faceted to an octagon in the body).
 * @see ../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/📐️style-contract.md
 * @see ../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/📐️style-volumes-contract.md
 * @see ../🧑‍🎨️rollout-brief.md
 */
import fs from "node:fs";
import path from "node:path";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

export const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
export type V = readonly [number, number];
export type P = readonly [number, number, number];
export type View = "elevation" | "front" | "plan";
export type Scale = 50 | 100 | 200 | 500;
export type Text = { readonly en: string; readonly de: string };
export type Decisions = Record<"essence" | "proportions" | "simplified" | "omitted", Text>;
export type Role = "body" | "detail" | "texture" | "glazing" | "ground";
export type Options = { readonly role?: Role; readonly material?: string; readonly taper?: readonly [number, number]; readonly holes?: readonly (readonly V[])[]; readonly weights?: readonly { readonly bone: string; readonly weight: number }[]; readonly far?: boolean };
/** 🪜️ The paint order of one part in elevation, front and plan; one number stands for all three. */
export type Z = number | readonly [number, number, number];
type M3 = readonly [P, P, P];
const TONES: Record<string, number> = { "hull-deep": 0.14, hull: 0.26, "hull-lift": 0.42, visor: 0.5, holo: 0.6, cyan: 0.86, magenta: 0.62, glow: 0.97 };
const ROLES: Record<string, Role> = { "hull-deep": "body", hull: "body", "hull-lift": "body", visor: "glazing", holo: "glazing", cyan: "detail", magenta: "detail", glow: "detail" };
const VIEWS = ["elevation", "front", "plan"] as const;
const DARKER: Record<string, string> = { "hull-lift": "hull", hull: "hull-deep" };
/** 🌒️ The swatch a part behind the body takes in the side elevation: one navy step darker. */
const seen = (swatch: string, view: View, o: Options): string => (o.far === true && view === "elevation" ? (DARKER[swatch] ?? swatch) : swatch);
const r4 = (n: number) => Math.round(n * 10000) / 10000 + 0;
const r6 = (n: number) => Math.round(n * 1000000) / 1000000 + 0;
const dot = (a: P, b: P) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: P, b: P): P => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: P): P => {
  const l = Math.hypot(...a);
  return [a[0] / l, a[1] / l, a[2] / l];
};
const IDENTITY: M3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const ring2 = (points: readonly V[]) => points.map(([a, b]) => [r4(a), r4(b)]);

/** 🔄️ The unit quaternion `[x, y, z, w]` of a rotation matrix given by its rows. */
function quaternion(m: M3): [number, number, number, number] {
  const [[a, b, c], [d, e, f], [g, h, i]] = m;
  const t = a + e + i;
  let q: [number, number, number, number];
  if (t > 0) {
    const s = Math.sqrt(t + 1) * 2;
    q = [(h - f) / s, (c - g) / s, (d - b) / s, s / 4];
  } else if (a > e && a > i) {
    const s = Math.sqrt(1 + a - e - i) * 2;
    q = [s / 4, (b + d) / s, (c + g) / s, (h - f) / s];
  } else if (e > i) {
    const s = Math.sqrt(1 + e - a - i) * 2;
    q = [(b + d) / s, s / 4, (f + h) / s, (c - g) / s];
  } else {
    const s = Math.sqrt(1 + i - a - e) * 2;
    q = [(c + g) / s, (f + h) / s, s / 4, (d - b) / s];
  }
  const l = Math.hypot(...q);
  return q.map((n) => r6(n / l)) as [number, number, number, number];
}

/** 🪞️ The points mirrored across the centre line (first coordinate negated), in reverse order so the winding stays. */
export const mirror = (points: readonly V[]): V[] => points.map(([x, y]) => [-x, y] as V).reverse();
/** 🪞️ The points mirrored across the forward axis of a plan (second coordinate negated). */
export const flip = (points: readonly V[]): V[] => points.map(([x, y]) => [x, -y] as V).reverse();
/** 🔷️ A half outline closed with its mirror image across the first coordinate. */
export const both = (half: readonly V[]): V[] => [...half, ...mirror(half)];
/** 🔶️ A half outline closed with its mirror image across the second coordinate. */
export const sides = (half: readonly V[]): V[] => [...half, ...flip(half)];
/** ⬢️ A rectangle with 45° chamfers; `c` is one size or the four corners lower-left, lower-right, upper-right, upper-left. */
export function box(x0: number, y0: number, x1: number, y1: number, c: number | readonly [number, number, number, number] = 0): V[] {
  const [a, b, d, e] = typeof c === "number" ? [c, c, c, c] : c;
  const out: V[] = [];
  const corner = (cut: number, p: V, q: V, at: V) => (cut > 0 ? out.push(p, q) : out.push(at));
  corner(a, [x0, y0 + a], [x0 + a, y0], [x0, y0]);
  corner(b, [x1 - b, y0], [x1, y0 + b], [x1, y0]);
  corner(d, [x1, y1 - d], [x1 - d, y1], [x1, y1]);
  corner(e, [x0 + e, y1], [x0, y1 - e], [x0, y1]);
  return out;
}
/** ⯃️ A regular octagon about a centre with the flat-to-flat half width `r`: the futuristic stand-in of every round plate. */
export const octagon = (cx: number, cy: number, r: number): V[] => box(cx - r, cy - r, cx + r, cy + r, r * (1 - Math.SQRT1_2) * 2);

/** 🖊️ The body and detail pens (paper millimetres) a figure-sized asset states on its shapes at each scale, so an outline never outweighs the plate it bounds. */
export const FIGURE_PENS: Record<Scale, { readonly body: number; readonly detail: number }> = { 50: { body: 0.13, detail: 0.09 }, 100: { body: 0.11, detail: 0.08 }, 200: { body: 0.09, detail: 0.07 }, 500: { body: 0.08, detail: 0.06 } };

/** 📄️ One scale of one asset: three drawings and one body on the rig of the asset. */
export class Sheet {
  readonly geometry: Record<View, Record<string, unknown>[]> = { elevation: [], front: [], plan: [] };
  readonly body: Record<string, unknown>[] = [];
  drawn: Decisions | null = null;
  modelled: Decisions | null = null;
  private view: View = "elevation";

  constructor(readonly atelier: Atelier, readonly scale: Scale, private readonly pens: { readonly body: number; readonly detail: number } | null) {}

  /** 👁️ Selects the view the following strokes are drawn in. */
  on(view: View): this {
    this.view = view;
    return this;
  }

  private local2(bone: string, [x, h]: V): V {
    if (this.view === "plan") return [r4(x), r4(h)];
    const y = h - this.atelier.datum;
    if (this.view !== "elevation") return [r4(x), r4(y)];
    const { o, m } = this.atelier.frame(bone);
    const [u, v] = m;
    const det = u[0] * v[1] - v[0] * u[1];
    const dx = x - o[0], dy = y - o[1];
    return [r4((dx * v[1] - v[0] * dy) / det), r4((u[0] * dy - dx * u[1]) / det)];
  }

  private draw(view: View, bone: string, id: string, swatch: string, z: number, role: Role, filled: boolean, geometry: Record<string, unknown>, extra: Record<string, unknown> = {}): void {
    if (TONES[swatch] === undefined) throw new Error(`unknown swatch ${swatch}`);
    this.atelier.frame(bone);
    if (this.geometry[view].some((s) => s.id === id)) throw new Error(`${this.atelier.folder} 1:${this.scale} ${view}: duplicate id ${id}`);
    if (this.scale === 500) role = "body";
    const pen = this.pens === null ? {} : role === "body" ? { penMm: this.pens.body } : role === "detail" || role === "glazing" ? { penMm: this.pens.detail } : {};
    this.geometry[view].push({ id, bone, role, z, filled, tone: TONES[swatch], swatch, ...pen, ...extra, ...geometry });
  }

  private poly(bone: string, points: readonly V[], closed: boolean): Record<string, unknown> {
    return { kind: "poly", points: points.map((p) => this.local2(bone, p)), closed };
  }

  /** 🛡️ A filled hull plate with the body outline; elevation points are rest-frame `[ahead, up]`, front `[left, up]`, plan `[ahead, left]`. */
  plate(bone: string, id: string, swatch: string, z: number, points: readonly V[], extra: Record<string, unknown> = {}): this {
    this.draw(this.view, bone, id, swatch, z, "body", true, this.poly(bone, points, true), extra);
    return this;
  }

  /** ✨️ A filled emissive strip or node with the detail outline. */
  strip(bone: string, id: string, swatch: string, z: number, points: readonly V[]): this {
    this.draw(this.view, bone, id, swatch, z, "detail", true, this.poly(bone, points, true));
    return this;
  }

  /** 🪟️ A filled pane (visor, canopy, hologram) with scan lines. */
  pane(bone: string, id: string, swatch: string, z: number, points: readonly V[], hatch: string | null = "scanline"): this {
    this.draw(this.view, bone, id, swatch, z, "glazing", true, this.poly(bone, points, true), hatch === null ? {} : { hatch });
    return this;
  }

  /** 〰️ A thin glowing line: a panel seam or a construction line. */
  seam(bone: string, id: string, swatch: string, z: number, points: readonly V[], role: "detail" | "texture" | "ground" = "detail"): this {
    this.draw(this.view, bone, id, swatch, z, role, false, this.poly(bone, points, false));
    return this;
  }

  /** ⭕️ A light ring: an annulus painted even-odd, its middle left open. */
  ring(bone: string, id: string, swatch: string, z: number, centre: V, outer: number, inner: number, role: "body" | "detail" = "body"): this {
    const [cx, cy] = this.local2(bone, centre);
    const circle = (r: number) => `M ${r4(cx - r)} ${cy} A ${r} ${r} 0 1 0 ${r4(cx + r)} ${cy} A ${r} ${r} 0 1 0 ${r4(cx - r)} ${cy} Z`;
    this.draw(this.view, bone, id, swatch, z, role, true, { kind: "path", d: `${circle(outer)} ${circle(inner)}` });
    return this;
  }

  /** 🔘️ A round emissive node or hub. */
  disc(bone: string, id: string, swatch: string, z: number, centre: V, r: number, role: "body" | "detail" = "detail"): this {
    const [cx, cy] = this.local2(bone, centre);
    this.draw(this.view, bone, id, swatch, z, role, true, { kind: "ellipse", cx, cy, rx: r, ry: r });
    return this;
  }

  private solve(bone: string, id: string, swatch: string, o: Options, geometry: Record<string, unknown>): this {
    if (TONES[swatch] === undefined) throw new Error(`unknown swatch ${swatch}`);
    if (this.body.some((s) => s.id === id)) throw new Error(`${this.atelier.folder} 1:${this.scale}: duplicate solid ${id}`);
    const material = o.material ?? this.atelier.materials[swatch];
    if (!this.atelier.asset.materials.some((m: { id: string }) => m.id === material)) throw new Error(`${this.atelier.folder}/${id}: unknown material ${material}`);
    this.body.push({ id, bone, material, role: this.scale === 500 ? "body" : (o.role ?? ROLES[swatch]), tone: TONES[swatch], swatch, ...geometry, ...(o.weights ? { weights: o.weights } : {}) });
    return this;
  }

  private extrude(bone: string, id: string, swatch: string, plane: string, profile: readonly V[], from: number, to: number, o: Options): this {
    if (!(from < to)) throw new Error(`${id}: from ${from} ≥ to ${to}`);
    return this.solve(bone, id, swatch, o, { kind: "extrude", plane, profile: ring2(profile), ...(o.holes ? { holes: o.holes.map(ring2) } : {}), from: r4(from), to: r4(to), ...(o.taper ? { taperTo: o.taper } : {}), ...this.atelier.placed(bone, [0, 0, 0], IDENTITY) });
  }

  /** 🧊️ A solid plate cut in the side view `[ahead, up]` and pushed across from `z0` to `z1`. */
  side(bone: string, id: string, swatch: string, points: readonly V[], z0: number, z1: number, o: Options = {}): this {
    return this.extrude(bone, id, swatch, "xy", points.map(([x, y]) => [x, y - this.atelier.datum] as V), Math.min(z0, z1), Math.max(z0, z1), o);
  }

  /** 🧊️ A solid plate cut in the front view `[left, up]` and pushed along from `x0` to `x1`. */
  fore(bone: string, id: string, swatch: string, points: readonly V[], x0: number, x1: number, o: Options = {}): this {
    const swap = (h: readonly V[]) => h.map(([z, y]) => [y - this.atelier.datum, z] as V);
    return this.extrude(bone, id, swatch, "yz", swap(points), Math.min(x0, x1), Math.max(x0, x1), { ...o, ...(o.holes ? { holes: o.holes.map(swap) } : {}) });
  }

  /** 🧊️ A solid plate cut in the plan `[ahead, left]` and pushed up from `y0` to `y1`. */
  top(bone: string, id: string, swatch: string, points: readonly V[], y0: number, y1: number, o: Options = {}): this {
    const swap = (h: readonly V[]) => h.map(([x, z]) => [z, x] as V);
    return this.extrude(bone, id, swatch, "zx", swap(points), Math.min(y0, y1) - this.atelier.datum, Math.max(y0, y1) - this.atelier.datum, { ...o, ...(o.holes ? { holes: o.holes.map(swap) } : {}) });
  }

  /** 🦴️ A solid plate written directly in the frame of its bone: the profile on `plane` (`xy` = (u, v) pushed along w, `yz` = (v, w) along u, `zx` = (w, u) along v). */
  bound(bone: string, id: string, swatch: string, plane: "xy" | "yz" | "zx", profile: readonly V[], from: number, to: number, o: Options = {}): this {
    this.atelier.frame(bone);
    if (!(from < to)) throw new Error(`${id}: from ${from} ≥ to ${to}`);
    return this.solve(bone, id, swatch, o, { kind: "extrude", plane, profile: ring2(profile), ...(o.holes ? { holes: o.holes.map(ring2) } : {}), from: r4(from), to: r4(to), ...(o.taper ? { taperTo: o.taper } : {}) });
  }

  /** 🧱️ A square-edged solid block between two opposite rest-frame corners. */
  block(bone: string, id: string, swatch: string, a0: P, b0: P, o: Options = {}): this {
    const a: P = [a0[0], a0[1] - this.atelier.datum, a0[2]], b: P = [b0[0], b0[1] - this.atelier.datum, b0[2]];
    const size = [0, 1, 2].map((i) => r4(Math.abs(b[i]! - a[i]!)));
    const centre: P = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
    const { m } = this.atelier.frame(bone);
    const axis = (k: number) => [0, 1, 2].findIndex((j) => Math.abs(m[k]![j]!) > 0.9999);
    const aligned = [0, 1, 2].map(axis);
    if (aligned.every((j) => j >= 0)) return this.solve(bone, id, swatch, o, { kind: "box", size: aligned.map((j) => size[j]!), transform: { translation: this.atelier.local(bone, centre) } });
    return this.solve(bone, id, swatch, o, { kind: "box", size, ...this.atelier.placed(bone, centre, IDENTITY) });
  }

  /** 📏️ A faceted solid strut from `a` to `b`: the section `[across, lateral]` (across is the normal of the strut in its vertical plane, or ahead for a vertical strut pointing up) pushed along it, scaled by `taper` towards `b`. */
  strut(bone: string, id: string, swatch: string, a0: P, b0: P, section: readonly V[], o: Options = {}): this {
    const a: P = [a0[0], a0[1] - this.atelier.datum, a0[2]], b: P = [b0[0], b0[1] - this.atelier.datum, b0[2]];
    const d = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    const ref: P = Math.abs(d[2]) > 0.95 ? [0, 1, 0] : [0, 0, 1];
    const k = dot(ref, d);
    const q = unit([ref[0] - k * d[0], ref[1] - k * d[1], ref[2] - k * d[2]]);
    const p = cross(q, d);
    const length = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    return this.solve(bone, id, swatch, o, { kind: "extrude", plane: "yz", profile: ring2(section), from: 0, to: r4(length), ...(o.taper ? { taperTo: o.taper } : {}), ...this.atelier.placed(bone, a, [d, p, q]) });
  }

  /** ⭕️ A solid profile of `[along, radius]` turned about the axis through the rest-frame `origin`; a profile that returns to its first point is a ring. */
  turned(bone: string, id: string, swatch: string, origin: P, axis: P, profile: readonly V[], o: Options = {}): this {
    return this.solve(bone, id, swatch, o, { kind: "revolve", profile: ring2(profile), axis: this.atelier.turn(bone, unit(axis)), origin: this.atelier.local(bone, [origin[0], origin[1] - this.atelier.datum, origin[2]]) });
  }

  /** 🧊️ `far` darkens the part by one navy step in the side elevation (a limb behind the body). One part in the three drawings and in the body: the profile in the plane of its bone (u along the bone, v its normal) pushed across the bone from `w0` to `w1` (bone-local, left is +). */
  prism(bone: string, id: string, swatch: string, z: Z, profile: readonly V[], w0: number, w1: number, o: Options = {}): this {
    const { o: origin } = this.atelier.frame(bone);
    const role = o.role ?? ROLES[swatch]!;
    const solid = { kind: "extruded", sweep: "w", z0: r4(origin[2] + Math.min(w0, w1)), z1: r4(origin[2] + Math.max(w0, w1)) };
    VIEWS.forEach((view, i) => this.draw(view, bone, id, seen(swatch, view, o), typeof z === "number" ? z : z[i]!, role, true, { kind: "poly", points: ring2(profile), closed: true }, { solid }));
    return this.bound(bone, id, swatch, "xy", profile, Math.min(w0, w1), Math.max(w0, w1), o);
  }

  /** 🧱️ A `prism` written in the rest frame: the side profile `[ahead, up]` of a part on a sagittal bone pushed across from the lateral rest positions `z0` to `z1`. */
  slab(bone: string, id: string, swatch: string, z: Z, points: readonly V[], z0: number, z1: number, o: Options = {}): this {
    const { o: origin, m } = this.atelier.frame(bone);
    const [u, v] = m;
    const det = u[0] * v[1] - v[0] * u[1];
    const profile = points.map(([x, h]) => [x, h - this.atelier.datum] as V).map(([x, y]) => [((x - origin[0]) * v[1] - v[0] * (y - origin[1])) / det, (u[0] * (y - origin[1]) - (x - origin[0]) * u[1]) / det] as V);
    return this.prism(bone, id, swatch, z, profile, z0 - origin[2], z1 - origin[2], o);
  }

  /** 🏺️ One part in the three drawings and in the body: the half profile `[along the bone, radius]` turned about the bone; the drawings show the turned profile, the body is faceted to an octagon of the same flat-to-flat width, one tapered ring per step of the profile. */
  lathe(bone: string, id: string, swatch: string, z: Z, profile: readonly V[], o: Options = {}): this {
    const role = o.role ?? ROLES[swatch]!;
    const first = profile[0]!, last = profile[profile.length - 1]!;
    const closed: V[] = [...(first[1] > 0 ? [[first[0], 0] as V] : []), ...profile, ...(last[1] > 0 ? [[last[0], 0] as V] : [])];
    const solid = { kind: "revolved", axisBone: bone, axis: "u", axisX: 0, axisZ: 0, mirror: true };
    VIEWS.forEach((view, i) => this.draw(view, bone, id, seen(swatch, view, o), typeof z === "number" ? z : z[i]!, role, true, { kind: "poly", points: ring2(closed), closed: true }, { solid }));
    let n = 0;
    for (let i = 0; i + 1 < profile.length; i++) {
      const [u0, a] = profile[i]!, [u1, b] = profile[i + 1]!;
      if (!(u1 > u0)) continue;
      const r = Math.max(a, b);
      this.bound(bone, n === 0 ? id : `${id}-${n}`, swatch, "yz", octagon(0, 0, r), u0, u1, { ...o, ...(a === b ? {} : { taper: [r6(a / r), r6(b / r)] as const }) });
      n += 1;
    }
    return this;
  }

  /** 📝️ The decisions of the drawing and of the body of this scale. */
  decide(drawn: Decisions, modelled: Decisions): this {
    this.drawn = drawn;
    this.modelled = modelled;
    return this;
  }
}

/** 🎨️ One asset in the futuristic style, every scale drawn and modelled by hand. */
export class Atelier {
  readonly asset: any;
  readonly sheets: Sheet[] = [];
  /** 📏️ The height of the plane every authored height is measured from, below the rest origin of the rig (a rig rooted at the hip states the hip height, so the figure is written in floor heights). */
  datum = 0;
  private readonly frames: Record<string, { o: P; m: M3 }> = {};

  /** 🧱️ `materials` names the asset material every swatch is built of unless a solid says otherwise; `pens` overrides the registry pens of the body and detail roles per scale (`null` keeps the registry pens). */
  constructor(readonly folder: string, readonly materials: Readonly<Record<string, string>>, private readonly pens: Record<Scale, { readonly body: number; readonly detail: number }> | null = FIGURE_PENS) {
    this.asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
    for (const [id, solved] of Object.entries(restFrames(this.asset.rig))) {
      const { o, u, v, w } = (solved as { frame: { o: P; u: P; v: P; w: P } }).frame;
      this.frames[id] = { o, m: [u, v, w] };
    }
  }

  frame(bone: string): { o: P; m: M3 } {
    const f = this.frames[bone];
    if (f === undefined) throw new Error(`${this.folder}: unknown bone ${bone}`);
    return f;
  }

  /** 📍️ A rest-frame point restated in the frame of a bone. */
  local(bone: string, p: P): [number, number, number] {
    const { o, m } = this.frame(bone);
    const d: P = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    return [r4(dot(d, m[0])), r4(dot(d, m[1])), r4(dot(d, m[2]))];
  }

  /** 🧭️ A rest-frame direction restated in the frame of a bone. */
  turn(bone: string, d: P): [number, number, number] {
    const { m } = this.frame(bone);
    return [r6(dot(d, m[0])), r6(dot(d, m[1])), r6(dot(d, m[2]))];
  }

  /** 🧷️ The transform that carries a solid written about `at` with the axes `axes` (rows: its own x, y, z in the rest frame) into the frame of a bone; nothing for the identity. */
  placed(bone: string, at: P, axes: M3): Record<string, unknown> {
    const { m } = this.frame(bone);
    const rows: M3 = [0, 1, 2].map((i) => [0, 1, 2].map((j) => dot(m[i]!, axes[j]!))) as never;
    const q = quaternion(rows);
    const t = this.local(bone, at);
    const still = Math.abs(q[3]) > 0.9999995;
    if (still && t.every((n) => n === 0)) return {};
    return { transform: { ...(still ? {} : { rotation: q }), ...(t.every((n) => n === 0) ? {} : { translation: t }) } };
  }

  /** 📄️ Opens the sheet of one scale. */
  sheet(scale: Scale): Sheet {
    const pens = this.asset.category === "humans" && scale === 500 ? { body: 0.04, detail: 0.03 } : this.pens?.[scale] ?? null;
    const sheet = new Sheet(this, scale, pens);
    this.sheets.push(sheet);
    return sheet;
  }

  /** 💾️ Writes the rendition file next to the asset: every sheet as `representations[scale]` and `volumes[scale]`, the valid range of each scale taken from the asset. */
  write(notes: Text): void {
    const text = (t: Text) => JSON.stringify(t);
    const decisions = (d: Decisions, pad: string) => `{\n${pad}  "essence": ${text(d.essence)},\n${pad}  "proportions": ${text(d.proportions)},\n${pad}  "simplified": ${text(d.simplified)},\n${pad}  "omitted": ${text(d.omitted)}\n${pad}}`;
    const list = (items: readonly Record<string, unknown>[], pad: string) => "[\n" + items.map((s) => pad + "  " + JSON.stringify(s)).join(",\n") + `\n${pad}]`;
    const representations = this.sheets.map((s) => {
      const real = this.asset.representations[`${s.scale}`];
      if (real?.status !== "authored" || s.drawn === null) throw new Error(`${this.folder} 1:${s.scale}: no realistic representation or no decisions`);
      return `      "${s.scale}": {\n        "status": "authored",\n        "denominator": ${s.scale},\n        "validRange": ${JSON.stringify(real.validRange)},\n        "geometry": {\n          "elevation": ${list(s.geometry.elevation, "          ")},\n          "front": ${list(s.geometry.front, "          ")},\n          "plan": ${list(s.geometry.plan, "          ")}\n        },\n        "decisions": ${decisions(s.drawn, "        ")}\n      }`;
    });
    const volumes = this.sheets.map((s) => {
      if (s.modelled === null) throw new Error(`${this.folder} 1:${s.scale}: no decisions`);
      return `      "${s.scale}": {\n        "status": "authored",\n        "denominator": ${s.scale},${this.asset.category === "humans" && s.scale === 500 ? '\n        "outlineMm": 0.04,' : ""}\n        "body": ${list(s.body, "        ")},\n        "decisions": ${decisions(s.modelled, "        ")}\n      }`;
    });
    const file = `{\n  "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",\n  "version": "semio.staffage-style/v1",\n  "rendition": {\n    "asset": ${JSON.stringify(this.asset.id)},\n    "style": "futuristic",\n    "provenance": { "author": "semio staffage atelier (futuristic)", "method": "handcrafted", "created": "2026-11-30", "notes": ${text(notes)} },\n    "representations": {\n${representations.join(",\n")}\n    },\n    "volumes": {\n${volumes.join(",\n")}\n    }\n  }\n}\n`;
    JSON.parse(file);
    const target = path.join(process.env.FUTURISTIC_OUT ?? path.join(CATALOG, this.folder, "🎭️styles", "futuristic"));
    fs.mkdirSync(target, { recursive: true });
    fs.writeFileSync(path.join(target, "🔣️.json"), file);
    console.log("wrote", this.folder, this.sheets.map((s) => `1:${s.scale} ${VIEWS.map((v) => s.geometry[v].length).join("/")} shapes, ${s.body.length} solids`).join(" · "));
  }
}
