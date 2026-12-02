/** 🧰️ Shared helpers of the court generators: bilingual text, rounding, world-to-bone solids, drawing shapes and the writer.
 *
 * Every number is designed in the asset frame (x ahead along the court, y up, z left; the playing surface is y = 0, the net axis x = 0) and converted here to the bone-local frame of the staffage schema.
 *
 * @see ../../📝️staffage-authoring.md
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🔣️.json */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

export type Text = { en: string; de: string };
export type Json = Record<string, unknown>;
export type Rect = { id: string; x0: number; x1: number; z0: number; z1: number };
export type Origin = { bone: string; x: number; y: number };

export const t = (en: string, de: string): Text => ({ en, de });
export const r = (value: number, digits = 4): number => Math.round(value * 10 ** digits) / 10 ** digits;
export const STAFFAGE = resolve(import.meta.dir, "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
export const TICKET = resolve(import.meta.dir, "../..");
export const EXPORTS = ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"];
export const SCALES = ["50", "100", "200", "500"] as const;
export const RANGES = { "50": [20, 75], "100": [75, 150], "200": [150, 350], "500": [350, 1000] } as const;

/** 📦️ A box between two world corners on a bone whose rest frame is the world frame shifted by `o`. */
export function box(o: Origin, id: string, material: string, role: string, tone: number, x: [number, number], y: [number, number], z: [number, number], extra: Json = {}): Json {
  return { id, kind: "box", bone: o.bone, material, role, tone, size: [r(x[1] - x[0]), r(y[1] - y[0]), r(z[1] - z[0])], transform: { translation: [r((x[0] + x[1]) / 2 - o.x), r((y[0] + y[1]) / 2 - o.y, 5), r((z[0] + z[1]) / 2)] }, ...extra };
}

/** 🧇️ A horizontal plate with a world outline (x, z) and holes, pushed from y0 to y1. */
export function plate(o: Origin, id: string, material: string, role: string, tone: number, outline: [number, number][], holes: [number, number][][], y: [number, number], extra: Json = {}): Json {
  const local = (ring: [number, number][]) => ring.map(([x, z]) => [r(z), r(x - o.x)]);
  return { id, kind: "extrude", bone: o.bone, material, role, tone, profile: local(outline), ...(holes.length > 0 ? { holes: holes.map(local) } : {}), plane: "zx", from: r(y[0] - o.y, 5), to: r(y[1] - o.y, 5), ...extra };
}

export const ring = (x0: number, x1: number, z0: number, z1: number): [number, number][] => [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];

/** 🖊️ A drawing shape of one view; plan and front points are asset rest coordinates, elevation points are bone-local. */
export function poly(id: string, bone: string, role: string, z: number, filled: boolean, tone: number, points: [number, number][], closed: boolean, extra: Json = {}): Json {
  return { id, bone, role, z, filled, tone, kind: "poly", points: points.map(([a, b]) => [r(a), r(b, 5)]), closed, ...extra };
}

export const planRect = (rect: Rect, bone: string, role: string, z: number, tone: number, extra: Json = {}): Json => poly(rect.id, bone, role, z, true, tone, ring(rect.x0, rect.x1, rect.z0, rect.z1), true, extra);

export const pens = (body: number, detail: number | null, texture: number | null, ground: number): Json => ({ body, detail, texture, glazing: null, ground });

export function representation(denominator: keyof typeof RANGES, penSet: Json, geometry: { elevation: Json[]; front: Json[]; plan: Json[] }, decisions: Record<string, Text>, hatches: Json[] = []): Json {
  return { status: "authored", denominator: Number(denominator), validRange: { minDenominator: RANGES[denominator][0], maxDenominator: RANGES[denominator][1] }, pens: penSet, hatches, geometry, decisions };
}

export const volume = (denominator: string, body: Json[], thermal: Json[], structure: Json[], decisions: Text[]): Json => ({ status: "authored", denominator: Number(denominator), body, thermal, structure, decisions });

export const anchor = (o: Origin, id: string, kind: string, x: number, y: number, z: number, title: Text, extra: Json = {}): Json => ({ id, bone: o.bone, x: r(x - o.x), y: r(y - o.y, 5), z: r(z), kind, title, ...extra });

export const layer = (id: string, title: Text, kind: string, material: string, thicknessM: number, conductivity: number, density: number, specificHeat: number, reference: string): Json => ({
  id, title, kind, material, thicknessM, resistanceM2KW: r(thicknessM / conductivity, 5), heatCapacityJM2K: Math.round(density * specificHeat * thicknessM), source: "authored-estimate", reference,
});

/** 💾️ Writes the asset document, to the catalog with `--save` and to the ticket's generated folder otherwise. */
export function save(category: string, asset: Json): string {
  const staged = !process.argv.includes("--save");
  const path = staged ? resolve(TICKET, "🗑️generated/courts", `${asset.id}.json`) : resolve(STAFFAGE, "🗂️catalog", category, String(asset.id), "🔣️.json");
  mkdirSync(dirname(path), { recursive: true });
  const schema = staged ? resolve(STAFFAGE, "🧬️schema/🔣️.json") + "#/$defs/AssetDocument" : "../../../🧬️schema/🔣️.json#/$defs/AssetDocument";
  writeFileSync(path, JSON.stringify({ $schema: schema, version: "semio.staffage/v2", asset }, null, 1) + "\n");
  console.log(path);
  return path;
}
