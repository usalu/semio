/** 🫧 Ticket-local look at the aquarell 3D volumes of one asset: the styled body posed by the rig, flat-shaded in the swatch colours, as three orthographic views (the 2D aquarell rendition laid over as outlines) and two axonometries in one SVG, plus the envelope against the realistic body.
 *
 * Usage: bun 🧰️aquarell-volumes-look.ts <category/slug> <pose|-|clip:id:timeS> <out.svg> [dark]
 */
import { readFileSync, writeFileSync } from "node:fs";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const [slug, pose, out, themeArg] = process.argv.slice(2) as [string, string, string, string | undefined];
const theme = themeArg === "dark" ? "dark" : "light";
const asset = JSON.parse(readFileSync(new URL(`${slug}/🔣️.json`, CATALOG), "utf8")).asset;
const rendition = JSON.parse(readFileSync(new URL(`${slug}/🎭️styles/aquarell/🔣️.json`, CATALOG), "utf8")).rendition;
const style = JSON.parse(readFileSync(new URL("🎭️styles/aquarell/🔣️.json", CATALOG), "utf8")).style;
const body = rendition.volumes["50"].body as { id: string; swatch: string; role: string }[];
const swatchOf = new Map(body.map((solid) => [solid.id, solid.swatch]));
const query = pose.startsWith("clip:") ? { kind: "clip", clip: pose.split(":")[1], timeS: Number(pose.split(":")[2]) } : { kind: "pose", pose: pose === "-" ? asset.presentation.defaultPose : pose };
const scale = { kind: "scale", scale: { denominator: 50 } };

type Box = [number, number, number, number, number, number];
const boxOf = (worlds: readonly { positions: Float64Array }[]): Box => {
  const b: Box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (const w of worlds) for (let i = 0; i < w.positions.length; i += 3) for (let k = 0; k < 3; k++) { b[k] = Math.min(b[k]!, w.positions[i + k]!); b[3 + k] = Math.max(b[3 + k]!, w.positions[i + k]!); }
  return b;
};
const rest = evaluateDrawing(asset, { kind: "pose", pose: asset.presentation.defaultPose } as never, scale as never);
const real = boxOf(worldSolids(asset, rest.bones as never, 50).filter((w) => (w as { texture?: boolean }).texture !== true));
const styled = structuredClone(asset);
styled.volumes["50"] = { ...styled.volumes["50"], body: body.map(({ swatch: _swatch, ...solid }) => solid) };
const mine = boxOf(worldSolids(styled, rest.bones as never, 50));
const tolerance = style.envelope.tolerance;
console.log(`${asset.id}: ${body.length} solids`);
["x", "y", "z"].forEach((axis, k) => {
  const [a, b] = [real[3 + k]! - real[k]!, mine[3 + k]! - mine[k]!];
  console.log(`  ${axis} real ${real[k]!.toFixed(3)}..${real[3 + k]!.toFixed(3)} (${a.toFixed(3)})  styled ${mine[k]!.toFixed(3)}..${mine[3 + k]!.toFixed(3)} (${b.toFixed(3)})  dev ${(((b - a) / a) * 100).toFixed(1)} %${Math.abs(b - a) / a > tolerance ? "  OUT" : ""}`);
});

const flat = structuredClone(asset);
const geometry = structuredClone(rendition.representations["50"].geometry);
for (const view of ["elevation", "front", "plan"]) geometry[view] = geometry[view].map(({ swatch: _swatch, ...shape }: Record<string, unknown>) => shape);
flat.representations["50"] = { ...flat.representations["50"], geometry, hatches: [], pens: { body: 0.25, detail: 0.13, texture: 0.1, glazing: 0.1, ground: 0.3 } };
delete flat.representations["50"].sections;
const drawn = evaluateDrawing(flat, query as never, scale as never);
const state = evaluateDrawing(asset, query as never, scale as never);
const worlds = worldSolids(styled, state.bones as never, 50);

type Projection = { name: string; x: [number, number, number]; y: [number, number, number]; d: [number, number, number]; view?: "elevation" | "front" | "plan" };
const norm = (v: number[]): [number, number, number] => { const n = Math.hypot(...v); return [v[0]! / n, v[1]! / n, v[2]! / n]; };
const cross = (a: number[], b: number[]): [number, number, number] => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
const axo = (name: string, towards: number[]): Projection => { const d = norm(towards); const x = norm(cross([0, 1, 0], d)); return { name, x, y: cross(d, x), d }; };
const FRONT_SIGN = Number(process.env["FRONT_SIGN"] ?? 1);
const PLAN_SIGN = Number(process.env["PLAN_SIGN"] ?? 1);
const projections: Projection[] = [
  { name: "elevation", x: [1, 0, 0], y: [0, 1, 0], d: [0, 0, -1], view: "elevation" },
  { name: "front", x: [0, 0, FRONT_SIGN], y: [0, 1, 0], d: [1, 0, 0], view: "front" },
  { name: "plan", x: [1, 0, 0], y: [0, 0, PLAN_SIGN], d: [0, 1, 0], view: "plan" },
  axo("axo front right", [1, 0.7, -1.2]),
  axo("axo rear left", [-1, 0.7, 1.2]),
  axo("axo front left", [1.2, 0.5, 1]),
];
const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const hex = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const paper = style.paper[theme] as string;
const LIGHT = norm([-0.5, 0.8, -0.45]);
const SIZE = 620;
const cells: string[] = [];
projections.forEach((p, index) => {
  const tris: { depth: number; pts: number[][]; fill: string }[] = [];
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const w of worlds) {
    const base = hex(style.swatches[swatchOf.get(w.id)!][theme]);
    for (let i = 0; i < w.indices.length; i += 3) {
      const v = [0, 1, 2].map((k) => { const j = w.indices[i + k]! * 3; return [w.positions[j]!, w.positions[j + 1]!, w.positions[j + 2]!]; });
      const n = cross([v[1]![0]! - v[0]![0]!, v[1]![1]! - v[0]![1]!, v[1]![2]! - v[0]![2]!], [v[2]![0]! - v[0]![0]!, v[2]![1]! - v[0]![1]!, v[2]![2]! - v[0]![2]!]);
      const len = Math.hypot(...n);
      if (!len || dot(n, p.d) <= 0) continue;
      const shade = 0.72 + 0.28 * Math.max(0, dot(n, LIGHT) / len);
      const pts = v.map((q) => [dot(q, p.x), dot(q, p.y)]);
      for (const q of pts) { x0 = Math.min(x0, q[0]!); x1 = Math.max(x1, q[0]!); y0 = Math.min(y0, q[1]!); y1 = Math.max(y1, q[1]!); }
      tris.push({ depth: (dot(v[0]!, p.d) + dot(v[1]!, p.d) + dot(v[2]!, p.d)) / 3, pts, fill: `rgb(${base.map((c) => Math.round(c * shade)).join(",")})` });
    }
  }
  const rings = p.view ? drawn.shapes[p.view].filter((e: { shape: { role: string } }) => e.shape.role !== "ground") : [];
  for (const e of rings) for (const ring of e.rings) for (const q of ring) { x0 = Math.min(x0, q.x); x1 = Math.max(x1, q.x); y0 = Math.min(y0, q.y); y1 = Math.max(y1, q.y); }
  tris.sort((a, b) => a.depth - b.depth);
  const k = (SIZE - 40) / Math.max(x1 - x0, y1 - y0);
  const [ox, oy] = [(index % 3) * SIZE + (SIZE - (x1 - x0) * k) / 2, Math.floor(index / 3) * SIZE + (SIZE + (y1 - y0) * k) / 2];
  const at = (q: readonly number[]) => `${(ox + (q[0]! - x0) * k).toFixed(1)},${(oy - (q[1]! - y0) * k).toFixed(1)}`;
  cells.push(tris.map((t) => `<path d="M${t.pts.map(at).join("L")}Z" fill="${t.fill}" stroke="${t.fill}" stroke-width="0.6"/>`).join(""));
  cells.push(rings.map((e: { closed: boolean; shape: { role: string }; rings: { x: number; y: number }[][] }) => e.rings.map((ring) => `<path d="M${ring.map((q) => at([q.x, q.y])).join("L")}${e.closed ? "Z" : ""}" fill="none" stroke="${e.shape.role === "body" ? "#e4007c" : "#00a0c8"}" stroke-width="${e.shape.role === "body" ? 1.1 : 0.5}" stroke-opacity="0.8"/>`).join("")).join(""));
  cells.push(`<text x="${(index % 3) * SIZE + 8}" y="${Math.floor(index / 3) * SIZE + 16}" font-family="sans-serif" font-size="13" fill="#888">${p.name}</text>`);
});
writeFileSync(out, `<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE * 3}" height="${SIZE * 2}" viewBox="0 0 ${SIZE * 3} ${SIZE * 2}"><rect width="100%" height="100%" fill="${paper}"/>${cells.join("")}</svg>`);
