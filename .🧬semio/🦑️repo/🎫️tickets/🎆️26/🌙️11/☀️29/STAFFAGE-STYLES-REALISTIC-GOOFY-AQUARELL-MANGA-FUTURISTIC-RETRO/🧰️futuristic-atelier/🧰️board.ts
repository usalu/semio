/** 📐️ The drawing board of the futuristic atelier: the tools every hand-drawn futuristic rendition is written with (plates, emissive strips, seams, light rings), in rest-pose metres.
 * Elevation points are written in the rest frame of the asset and restated in the plane of their bone (u, v); front (lateral, up) and plan (ahead, lateral) points are written as the rendition stores them.
 * @see ../📐️style-contract.md
 */
import fs from "node:fs";
import path from "node:path";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

export const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
export type V = readonly [number, number];
export type View = "elevation" | "front" | "plan";
type Text = { readonly en: string; readonly de: string };
const TONES: Record<string, number> = { "hull-deep": 0.14, hull: 0.26, "hull-lift": 0.42, visor: 0.5, holo: 0.6, cyan: 0.86, magenta: 0.62, glow: 0.97 };
const round = (n: number) => Math.round(n * 10000) / 10000 + 0;

/** 🪞️ The points mirrored across the centre line (x → −x), in reverse order so the winding stays. */
export const mirror = (points: readonly V[]): V[] => points.map(([x, y]) => [-x, y] as V).reverse();
/** 🪞️ The points mirrored across the forward axis of a plan (y → −y). */
export const flip = (points: readonly V[]): V[] => points.map(([x, y]) => [x, -y] as V).reverse();
/** 🔷️ A half outline (centre line to the right) closed with its mirror image. */
export const both = (half: readonly V[]): V[] => [...half, ...mirror(half)];
/** 🔶️ A half outline of a plan (centre line to the left of the asset) closed with its reflection. */
export const sides = (half: readonly V[]): V[] => [...half, ...flip(half)];
/** ⬢️ A box with 45° chamfers; `c` is one size or the four corners lower-left, lower-right, upper-right, upper-left. */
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
/** ⯃️ A regular octagon about a centre: the futuristic stand-in of every round plate. */
export const octagon = (cx: number, cy: number, r: number): V[] => box(cx - r, cy - r, cx + r, cy + r, r * (1 - Math.SQRT1_2) * 2);

/** 🎨️ One drawing in three views on the rig of one asset. */
export class Drawing {
  readonly geometry: Record<View, Record<string, unknown>[]> = { elevation: [], front: [], plan: [] };
  readonly asset: any;
  private readonly frames: Record<string, { frame: { o: readonly number[]; u: readonly number[]; v: readonly number[] } }>;
  private view: View = "elevation";

  /** ✒️ `pens` overrides the registry pens of the body and detail roles for a small asset (paper millimetres), so an outline never outweighs the plate it bounds. */
  constructor(readonly folder: string, private readonly pens: { readonly body: number; readonly detail: number } | null = null) {
    this.asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
    this.frames = restFrames(this.asset.rig) as never;
  }

  /** 👁️ Selects the view the following strokes are drawn in. */
  on(view: View): this {
    this.view = view;
    return this;
  }

  /** 🧭️ Side-elevation points of the rest pose restated in the plane of a bone (u, v): the profile of a solid. */
  profile(bone: string, points: readonly V[]): V[] {
    return points.map((p) => this.local(bone, p, true));
  }

  private local(bone: string, [x, y]: V, always = false): V {
    if (this.view !== "elevation" && !always) return [round(x), round(y)];
    const f = this.frames[bone];
    if (f === undefined) throw new Error(`${this.folder}: unknown bone ${bone}`);
    const { o, u, v } = f.frame;
    const det = u[0]! * v[1]! - v[0]! * u[1]!;
    const dx = x - o[0]!, dy = y - o[1]!;
    return [round((dx * v[1]! - v[0]! * dy) / det), round((u[0]! * dy - dx * u[1]!) / det)];
  }

  private push(bone: string, id: string, swatch: string, z: number, role: string, filled: boolean, geometry: Record<string, unknown>, extra: Record<string, unknown> = {}): this {
    if (TONES[swatch] === undefined) throw new Error(`unknown swatch ${swatch}`);
    if (this.geometry[this.view].some((s) => s.id === id)) throw new Error(`${this.folder} ${this.view}: duplicate id ${id}`);
    const pen = this.pens === null ? {} : role === "body" ? { penMm: this.pens.body } : role === "detail" || role === "glazing" ? { penMm: this.pens.detail } : {};
    this.geometry[this.view].push({ id, bone, role, z, filled, tone: TONES[swatch], swatch, ...pen, ...extra, ...geometry });
    return this;
  }

  /** 🛡️ A filled hull plate with the body outline. */
  plate(bone: string, id: string, swatch: string, z: number, points: readonly V[], extra: Record<string, unknown> = {}): this {
    return this.push(bone, id, swatch, z, "body", true, { kind: "poly", points: points.map((p) => this.local(bone, p)), closed: true }, extra);
  }

  /** ✨️ A filled emissive strip or node with the detail outline. */
  strip(bone: string, id: string, swatch: string, z: number, points: readonly V[]): this {
    return this.push(bone, id, swatch, z, "detail", true, { kind: "poly", points: points.map((p) => this.local(bone, p)), closed: true });
  }

  /** 🪟️ A filled translucent pane (visor, canopy, hologram) with scan lines. */
  pane(bone: string, id: string, swatch: string, z: number, points: readonly V[], hatch: string | null = "scanline"): this {
    return this.push(bone, id, swatch, z, "glazing", true, { kind: "poly", points: points.map((p) => this.local(bone, p)), closed: true }, hatch === null ? {} : { hatch });
  }

  /** 〰️ A thin glowing line: a panel seam or a construction line. */
  seam(bone: string, id: string, swatch: string, z: number, points: readonly V[], role: "detail" | "texture" | "ground" = "detail"): this {
    return this.push(bone, id, swatch, z, role, false, { kind: "poly", points: points.map((p) => this.local(bone, p)), closed: false });
  }

  /** ⭕️ A light ring: an annulus painted even-odd, its middle left open. */
  ring(bone: string, id: string, swatch: string, z: number, centre: V, outer: number, inner: number, role: "body" | "detail" = "body"): this {
    const [cx, cy] = this.local(bone, centre);
    const circle = (r: number) => `M ${round(cx - r)} ${cy} A ${r} ${r} 0 1 0 ${round(cx + r)} ${cy} A ${r} ${r} 0 1 0 ${round(cx - r)} ${cy} Z`;
    return this.push(bone, id, swatch, z, role, true, { kind: "path", d: `${circle(outer)} ${circle(inner)}` });
  }

  /** 🔘️ A round emissive node or hub. */
  disc(bone: string, id: string, swatch: string, z: number, centre: V, r: number, role: "body" | "detail" = "detail"): this {
    const [cx, cy] = this.local(bone, centre);
    return this.push(bone, id, swatch, z, role, true, { kind: "ellipse", cx, cy, rx: r, ry: r });
  }

  /** 🧊️ A part that turns out of the planes of the drawing (an arm, a hand): its profile in the plane of its bone (u along the bone, v its normal) with the solid placement that carries it, the same in every view. */
  solid(bone: string, id: string, swatch: string, z: number, profile: readonly V[], solid: Record<string, unknown>, role: "body" | "detail" = "body"): this {
    return this.push(bone, id, swatch, z, role, true, { kind: "poly", points: profile.map(([u, v]) => [round(u), round(v)]), closed: true }, { solid });
  }

  /** 💾️ Writes the rendition file next to the asset. */
  write(decisions: Record<"essence" | "proportions" | "simplified" | "omitted", Text>, notes: Text): void {
    const bones = new Set(this.asset.rig.bones.map((b: { id: string }) => b.id));
    for (const view of ["elevation", "front", "plan"] as const) for (const s of this.geometry[view]) if (!bones.has(s.bone)) throw new Error(`${this.folder} ${view}/${s.id}: unknown bone ${s.bone}`);
    const shapes = (view: View) => "[\n" + this.geometry[view].map((s) => "            " + JSON.stringify(s)).join(",\n") + "\n          ]";
    const text = (t: Text) => JSON.stringify(t);
    const file = `{
  "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",
  "version": "semio.staffage-style/v1",
  "rendition": {
    "asset": ${JSON.stringify(this.asset.id)},
    "style": "futuristic",
    "provenance": { "author": "semio staffage atelier (futuristic)", "method": "handcrafted", "created": "2026-11-29", "notes": ${text(notes)} },
    "representations": {
      "50": {
        "status": "authored",
        "denominator": 50,
        "validRange": { "minDenominator": 20, "maxDenominator": 75 },
        "geometry": {
          "elevation": ${shapes("elevation")},
          "front": ${shapes("front")},
          "plan": ${shapes("plan")}
        },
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
    JSON.parse(file);
    const target = path.join(CATALOG, this.folder, "🎭️styles", "futuristic");
    fs.mkdirSync(target, { recursive: true });
    fs.writeFileSync(path.join(target, "🔣️.json"), file);
    console.log("wrote", this.folder, Object.entries(this.geometry).map(([view, list]) => `${view} ${list.length}`).join(" · "));
  }
}
