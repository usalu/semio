/** 🧊️ The modelling bench of the futuristic atelier: the tools every handcrafted futuristic volume is written with (chamfered plates, faceted struts, light rings, emissive strips), in rest-pose metres.
 * Every point is written in the rest frame of the asset `[ahead, up, left]` and restated in the frame of its bone `(u, v, w)`; a plate that leaves the planes of its bone carries the turn as its `transform`.
 * @see ../📐️style-volumes-contract.md
 * @see ../🧑‍🎨️volume-modelling-brief.md
 */
import fs from "node:fs";
import path from "node:path";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

export const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
export type V = readonly [number, number];
export type P = readonly [number, number, number];
type M3 = readonly [P, P, P];
type Text = { readonly en: string; readonly de: string };
export type Options = { readonly role?: "body" | "detail" | "texture" | "glazing" | "ground"; readonly material?: string; readonly taper?: readonly [number, number]; readonly holes?: readonly (readonly V[])[] };
const TONES: Record<string, number> = { "hull-deep": 0.14, hull: 0.26, "hull-lift": 0.42, visor: 0.5, holo: 0.6, cyan: 0.86, magenta: 0.62, glow: 0.97 };
const ROLES: Record<string, string> = { "hull-deep": "body", hull: "body", "hull-lift": "body", visor: "glazing", holo: "glazing", cyan: "detail", magenta: "detail", glow: "detail" };
const r4 = (n: number) => Math.round(n * 10000) / 10000 + 0;
const r6 = (n: number) => Math.round(n * 1000000) / 1000000 + 0;
const dot = (a: P, b: P) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: P, b: P): P => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: P): P => {
  const l = Math.hypot(...a);
  return [a[0] / l, a[1] / l, a[2] / l];
};
const IDENTITY: M3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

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

/** 🪞️ The points mirrored across the centre line (first coordinate negated), in reverse order. */
export const mirror = (points: readonly V[]): V[] => points.map(([x, y]) => [-x, y] as V).reverse();
/** 🔷️ A half outline closed with its mirror image across the first coordinate. */
export const both = (half: readonly V[]): V[] => [...half, ...mirror(half)];
/** 🔶️ A half outline closed with its mirror image across the second coordinate. */
export const sides = (half: readonly V[]): V[] => [...half, ...half.map(([x, y]) => [x, -y] as V).reverse()];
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
/** ⯃️ A regular octagon about a centre with the flat-to-flat half width `r`. */
export const octagon = (cx: number, cy: number, r: number): V[] => box(cx - r, cy - r, cx + r, cy + r, r * (1 - Math.SQRT1_2) * 2);

/** 🗿️ One handcrafted futuristic body on the rig of one asset. */
export class Model {
  readonly body: Record<string, unknown>[] = [];
  readonly asset: any;
  private readonly frames: Record<string, { o: P; m: M3 }> = {};

  /** 🧱️ `materials` names the asset material every swatch is built of unless a solid says otherwise. */
  constructor(readonly folder: string, private readonly materials: Readonly<Record<string, string>>) {
    this.asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
    for (const [id, solved] of Object.entries(restFrames(this.asset.rig))) {
      const { o, u, v, w } = (solved as { frame: { o: P; u: P; v: P; w: P } }).frame;
      this.frames[id] = { o, m: [u, v, w] };
    }
  }

  private frame(bone: string): { o: P; m: M3 } {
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
  private turn(bone: string, d: P): [number, number, number] {
    const { m } = this.frame(bone);
    return [r6(dot(d, m[0])), r6(dot(d, m[1])), r6(dot(d, m[2]))];
  }

  /** 🧷️ The transform that carries a solid written about `at` with the axes `axes` (rows: its own x, y, z in the rest frame) into the frame of a bone; nothing for the identity. */
  private placed(bone: string, at: P, axes: M3): Record<string, unknown> {
    const { m } = this.frame(bone);
    const rows: M3 = [0, 1, 2].map((i) => [0, 1, 2].map((j) => dot(m[i]!, axes[j]!))) as never;
    const q = quaternion(rows);
    const t = this.local(bone, at);
    const still = Math.abs(q[3]) > 0.9999995;
    if (still && t.every((n) => n === 0)) return {};
    return { transform: { ...(still ? {} : { rotation: q }), ...(t.every((n) => n === 0) ? {} : { translation: t }) } };
  }

  private push(bone: string, id: string, swatch: string, o: Options, geometry: Record<string, unknown>): this {
    if (TONES[swatch] === undefined) throw new Error(`unknown swatch ${swatch}`);
    if (this.body.some((s) => s.id === id)) throw new Error(`${this.folder}: duplicate id ${id}`);
    const material = o.material ?? this.materials[swatch];
    if (!this.asset.materials.some((m: { id: string }) => m.id === material)) throw new Error(`${this.folder}/${id}: unknown material ${material}`);
    this.body.push({ id, bone, material, role: o.role ?? ROLES[swatch], tone: TONES[swatch], swatch, ...geometry });
    return this;
  }

  private extrude(bone: string, id: string, swatch: string, plane: string, profile: readonly V[], from: number, to: number, o: Options): this {
    if (!(from < to)) throw new Error(`${id}: from ${from} ≥ to ${to}`);
    const ring = (points: readonly V[]) => points.map(([a, b]) => [r4(a), r4(b)]);
    return this.push(bone, id, swatch, o, { kind: "extrude", plane, profile: ring(profile), ...(o.holes ? { holes: o.holes.map(ring) } : {}), from: r4(from), to: r4(to), ...(o.taper ? { taperTo: o.taper } : {}), ...this.placed(bone, [0, 0, 0], IDENTITY) });
  }

  /** 🛡️ A plate cut in the side view `[ahead, up]` and pushed across from `z0` to `z1`. */
  side(bone: string, id: string, swatch: string, points: readonly V[], z0: number, z1: number, o: Options = {}): this {
    return this.extrude(bone, id, swatch, "xy", points, Math.min(z0, z1), Math.max(z0, z1), o);
  }

  /** 🛡️ A plate cut in the front view `[left, up]` and pushed along from `x0` to `x1`. */
  front(bone: string, id: string, swatch: string, points: readonly V[], x0: number, x1: number, o: Options = {}): this {
    return this.extrude(bone, id, swatch, "yz", points.map(([z, y]) => [y, z] as V), Math.min(x0, x1), Math.max(x0, x1), { ...o, ...(o.holes ? { holes: o.holes.map((h) => h.map(([z, y]) => [y, z] as V)) } : {}) });
  }

  /** 🛡️ A plate cut in the plan `[ahead, left]` and pushed up from `y0` to `y1`. */
  plan(bone: string, id: string, swatch: string, points: readonly V[], y0: number, y1: number, o: Options = {}): this {
    return this.extrude(bone, id, swatch, "zx", points.map(([x, z]) => [z, x] as V), Math.min(y0, y1), Math.max(y0, y1), { ...o, ...(o.holes ? { holes: o.holes.map((h) => h.map(([x, z]) => [z, x] as V)) } : {}) });
  }

  /** 🦴️ A plate written directly in the frame of its bone: the profile on `plane` (`xy` = (u, v) pushed along w, `yz` = (v, w) along u, `zx` = (w, u) along v). */
  bound(bone: string, id: string, swatch: string, plane: "xy" | "yz" | "zx", profile: readonly V[], from: number, to: number, o: Options = {}): this {
    this.frame(bone);
    const ring = (points: readonly V[]) => points.map(([a, b]) => [r4(a), r4(b)]);
    return this.push(bone, id, swatch, o, { kind: "extrude", plane, profile: ring(profile), ...(o.holes ? { holes: o.holes.map(ring) } : {}), from: r4(from), to: r4(to), ...(o.taper ? { taperTo: o.taper } : {}) });
  }

  /** 🧱️ A square-edged block between two opposite corners. */
  block(bone: string, id: string, swatch: string, a: P, b: P, o: Options = {}): this {
    const size = [0, 1, 2].map((i) => r4(Math.abs(b[i]! - a[i]!)));
    const centre: P = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
    return this.push(bone, id, swatch, o, { kind: "box", size, ...this.placed(bone, centre, IDENTITY) });
  }

  /** 📏️ A faceted strut from `a` to `b`: the section `[across, lateral]` (across is the normal of the strut in its vertical plane, or ahead for a vertical strut pointing up) pushed along it, scaled by `taper` towards `b`. */
  strut(bone: string, id: string, swatch: string, a: P, b: P, section: readonly V[], o: Options = {}): this {
    const d = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    const ref: P = Math.abs(d[2]) > 0.95 ? [0, 1, 0] : [0, 0, 1];
    const k = dot(ref, d);
    const q = unit([ref[0] - k * d[0], ref[1] - k * d[1], ref[2] - k * d[2]]);
    const p = cross(q, d);
    const length = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    return this.push(bone, id, swatch, o, { kind: "extrude", plane: "yz", profile: section.map(([s, t]) => [r4(s), r4(t)]), from: 0, to: r4(length), ...(o.taper ? { taperTo: o.taper } : {}), ...this.placed(bone, a, [d, p, q]) });
  }

  /** ⭕️ A profile of `[along, radius]` turned about the axis through `origin`; a profile that returns to its first point is a ring. */
  turned(bone: string, id: string, swatch: string, origin: P, axis: P, profile: readonly V[], o: Options = {}): this {
    return this.push(bone, id, swatch, o, { kind: "revolve", profile: profile.map(([s, t]) => [r4(s), r4(t)]), axis: this.turn(bone, unit(axis)), origin: this.local(bone, origin) });
  }

  /** 💾️ Writes `rendition.volumes["50"]` into the rendition file, leaving everything else as it is. */
  write(decisions: Record<"essence" | "proportions" | "simplified" | "omitted", Text>): void {
    const file = path.join(CATALOG, this.folder, "🎭️styles", "futuristic", "🔣️.json");
    const before = fs.readFileSync(file, "utf8");
    const tail = "\n    }\n  }\n}\n";
    const existing = before.indexOf(',\n    "volumes": {');
    const head = existing >= 0 ? before.slice(0, existing) : before.endsWith(tail) ? before.slice(0, -tail.length) + "\n    }" : null;
    if (head === null) throw new Error(`${file}: unexpected layout`);
    const text = (t: Text) => JSON.stringify(t);
    const after = `${head},
    "volumes": {
      "50": {
        "status": "authored",
        "denominator": 50,
        "body": [
${this.body.map((s) => "          " + JSON.stringify(s)).join(",\n")}
        ],
        "decisions": {
          "essence": ${text(decisions.essence)},
          "proportions": ${text(decisions.proportions)},
          "simplified": ${text(decisions.simplified)},
          "omitted": ${text(decisions.omitted)}
        }
      }
    }
  }
}
`;
    const parsed = JSON.parse(after);
    if (parsed.rendition.representations === undefined || parsed.rendition.volumes["50"].body.length !== this.body.length) throw new Error(`${file}: splice failed`);
    fs.writeFileSync(file, after);
    console.log("wrote", this.folder, this.body.length, "solids");
  }
}
