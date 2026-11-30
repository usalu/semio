/** 🔭️ Ticket-local preview of the futuristic renditions through the real evaluator: `repo ./🧰️futuristic-preview.ts <asset> [--pose id | --rest] [--realistic] [--mode dark|light] [--line] [--zoom pxPerMm] [--out file.svg]`.
 * The rendition geometry replaces the 1:50 geometry of a copy of the asset, so every shape is carried by its bone exactly as depiction will carry it; paint (stepped bands, glow outline) is emulated here until the style paint of depiction exists. Prints the envelope of each view against the realistic one at the same pose.
 * @see ./📐️style-contract.md
 */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const VIEWS = ["elevation", "front", "plan"] as const;
const STYLE = "futuristic";
const args = process.argv.slice(2);
const flag = (name: string) => args.includes(`--${name}`);
const option = (name: string, fallback: string) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1]! : fallback);
const valued = new Set(["pose", "mode", "zoom", "out"]);
const names = args.filter((a, i) => !a.startsWith("--") && !(i > 0 && args[i - 1]!.startsWith("--") && valued.has(args[i - 1]!.slice(2))));
const mode = option("mode", "dark") as "dark" | "light";
const read = (file: string) => JSON.parse(fs.readFileSync(file, "utf8"));
const style = flag("realistic") ? null : read(path.join(CATALOG, "🎭️styles", STYLE, "🔣️.json")).style;

type Ring = readonly { readonly x: number; readonly y: number }[];
type Box = [number, number, number, number];
const grow = (box: Box, rings: readonly Ring[]) => { for (const ring of rings) for (const p of ring) { box[0] = Math.min(box[0], p.x); box[1] = Math.min(box[1], p.y); box[2] = Math.max(box[2], p.x); box[3] = Math.max(box[3], p.y); } };
const extent = (shapes: readonly { shape: { role: string }; rings: readonly Ring[] }[]): Box => { const box: Box = [Infinity, Infinity, -Infinity, -Infinity]; for (const e of shapes) if (e.shape.role !== "ground") grow(box, e.rings); return box; };
const hex = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const mix = (a: string, b: string, t: number) => "#" + hex(a).map((v, i) => Math.round(v + (hex(b)[i]! - v) * t).toString(16).padStart(2, "0")).join("");

function stateOf(asset: any, geometry: any | null, pose: string) {
  const copy = structuredClone(asset);
  if (geometry !== null) { copy.representations["50"].geometry = geometry; copy.representations["50"].hatches = style.hatches; copy.representations["50"].pens = style.pens["50"]; delete copy.representations["50"].sections; }
  if (pose === "@rest") copy.poses.push({ ...structuredClone(copy.poses[0]), id: "rest-preview", bones: {}, ground: undefined, contacts: undefined });
  return evaluate(copy, { kind: "pose", pose: pose === "@rest" ? "rest-preview" : pose }, { kind: "scale", scale: { denominator: 50 } } as never);
}

function sheet(a: string): string {
  const asset = read(path.join(CATALOG, a, "🔣️.json")).asset;
  const pose = flag("rest") ? "@rest" : option("pose", asset.presentation.defaultPose);
  const real = stateOf(asset, null, pose);
  const rendition = style === null ? null : read(path.join(CATALOG, a, "🎭️styles", STYLE, "🔣️.json")).rendition;
  const swatches: Record<string, string[]> = {};
  let geometry: any = null;
  if (rendition !== null) {
    geometry = {};
    for (const view of VIEWS) { swatches[view] = rendition.representations["50"].geometry[view].map((s: any) => s.swatch); geometry[view] = rendition.representations["50"].geometry[view].map(({ swatch, ...rest }: any) => rest); }
  }
  const state = rendition === null ? real : stateOf(asset, geometry, pose);
  const pxPerMm = Number(option("zoom", "8"));
  const k = 20 * pxPerMm;
  const paper = style === null ? (mode === "dark" ? "#111111" : "#ffffff") : style.paper[mode];
  const ink = style === null ? (mode === "dark" ? "#eeeeee" : "#111111") : style.ink[mode];
  const pens = rendition === null ? asset.representations["50"].pens : style.pens["50"];
  let cursor = 20;
  const boxes: Box[] = [];
  const parts: string[] = [];
  let clip = 0;
  for (const view of VIEWS) {
    const box = extent(state.shapes[view] as never);
    const realBox = extent(real.shapes[view] as never);
    boxes.push(box);
    const w = box[2] - box[0], h = box[3] - box[1], rw = realBox[2] - realBox[0], rh = realBox[3] - realBox[1];
    const dev = Math.max(Math.abs(box[0] - realBox[0]) / rw, Math.abs(box[2] - realBox[2]) / rw, Math.abs(box[1] - realBox[1]) / rh, Math.abs(box[3] - realBox[3]) / rh);
    console.log(a.split("/")[1], pose, view, "styled", box.map((v) => v.toFixed(3)).join(" "), "real", realBox.map((v) => v.toFixed(3)).join(" "), `size ${(w / rw - 1) * 100 | 0}% ${(h / rh - 1) * 100 | 0}%`, "edge deviation", dev.toFixed(3), style !== null && dev > style.envelope.tolerance ? "ENVELOPE!" : "");
    const all: Box = [Math.min(box[0], realBox[0]), Math.min(box[1], realBox[1]), Math.max(box[2], realBox[2]), Math.max(box[3], realBox[3])];
    const ox = cursor - all[0] * k, oy = 30 + all[3] * k;
    const X = (x: number) => (ox + x * k).toFixed(2), Y = (y: number) => (oy - y * k).toFixed(2);
    const d = (rings: readonly Ring[], closed: boolean) => rings.map((r) => "M" + r.map((p) => `${X(p.x)} ${Y(p.y)}`).join("L") + (closed ? "Z" : "")).join("");
    if (flag("ghost")) parts.push(`<rect x="${X(realBox[0])}" y="${Y(realBox[3])}" width="${(rw * k).toFixed(2)}" height="${(rh * k).toFixed(2)}" fill="none" stroke="#ff8800" stroke-width="0.6" stroke-dasharray="4 3"/>`);
    const order = (state.shapes[view] as any[]).map((e, index) => ({ e, index })).sort((p, q) => p.e.shape.z - q.e.shape.z || p.index - q.index);
    for (const { e, index } of order) {
      const s = e.shape;
      const pen = (s.penMm ?? pens[s.role] ?? 0.13) * pxPerMm;
      const path = d(e.rings, e.closed && s.filled);
      if (rendition === null) {
        const tone = Math.round((mode === "dark" ? 1 - s.tone : s.tone) * 255).toString(16).padStart(2, "0");
        parts.push(`<path d="${path}" fill="${s.filled && !flag("line") ? `#${tone}${tone}${tone}` : s.filled ? paper : "none"}" fill-rule="evenodd" stroke="${ink}" stroke-width="${pen.toFixed(2)}" stroke-linejoin="round"/>`);
        continue;
      }
      const sw = style.swatches[swatches[view]![index]!];
      if (sw === undefined) throw new Error(`unknown swatch ${swatches[view]![index]} on ${view}/${s.id}`);
      const colour = sw[mode] as string;
      const line = s.filled ? ink : flag("line") ? ink : colour;
      if (s.filled) {
        if (flag("line")) parts.push(`<path d="${path}" fill="${paper}" fill-rule="evenodd"/>`);
        else {
          parts.push(`<path d="${path}" fill="${colour}" fill-rule="evenodd"/>`);
          const steps = style.paint.fill.steps as number;
          const b: Box = [Infinity, Infinity, -Infinity, -Infinity];
          grow(b, e.rings);
          const span = (b[2] - b[0] + (b[3] - b[1])) * k;
          if (span > 6 * pxPerMm && steps > 1) {
            clip += 1;
            parts.push(`<clipPath id="c${clip}"><path d="${path}" clip-rule="evenodd"/></clipPath><g clip-path="url(#c${clip})">`);
            const x0 = Number(X(b[0])), y0 = Number(Y(b[3]));
            for (let i = 0; i < steps; i += 1) {
              const t = i / (steps - 1);
              const shade = t < 0.5 ? mix(colour, "#ffffff", (0.5 - t) * 0.12) : mix(colour, "#000000", (t - 0.5) * 0.5);
              const a0 = (span * i) / steps, a1 = (span * (i + 1)) / steps;
              parts.push(`<path d="M${x0 + a0} ${y0}L${x0 + a1} ${y0}L${x0} ${y0 + a1}L${x0} ${y0 + a0}Z" fill="${shade}"/>`);
            }
            parts.push("</g>");
          }
          const hatch = style.hatches.find((h: any) => h.id === s.hatch);
          if (hatch !== undefined) {
            clip += 1;
            const lines: string[] = [];
            for (let y = Number(Y(b[3])); y < Number(Y(b[1])); y += hatch.spacingMm * pxPerMm) lines.push(`M${X(b[0])} ${y.toFixed(2)}H${X(b[2])}`);
            parts.push(`<clipPath id="c${clip}"><path d="${path}" clip-rule="evenodd"/></clipPath><path clip-path="url(#c${clip})" d="${lines.join("")}" stroke="${ink}" stroke-opacity="0.45" stroke-width="${(hatch.penMm * pxPerMm).toFixed(2)}" fill="none"/>`);
          }
        }
      }
      for (const [factor, opacity] of [[3.4, 0.1], [2, 0.22], [1, 1]] as const) parts.push(`<path d="${path}" fill="none" stroke="${factor === 1 && !s.filled && !flag("line") ? mix(line, "#ffffff", mode === "dark" ? 0.35 : 0) : line}" stroke-opacity="${opacity}" stroke-width="${(pen * factor).toFixed(2)}" stroke-linejoin="miter" stroke-linecap="butt"/>`);
    }
    parts.push(`<text x="${cursor}" y="14" font-family="monospace" font-size="12" fill="${ink}">${view} ${(w * 20).toFixed(1)}×${(h * 20).toFixed(1)} mm</text>`);
    cursor += (all[2] - all[0]) * k + 40;
  }
  const height = Math.max(...boxes.map((b) => (b[3] - Math.min(0, b[1])) * k)) + 90;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${cursor.toFixed(0)}" height="${height.toFixed(0)}" viewBox="0 0 ${cursor.toFixed(0)} ${height.toFixed(0)}"><rect width="100%" height="100%" fill="${paper}"/>${parts.join("")}</svg>`;
}

for (const a of ASSETS) {
  if (names.length > 0 && !names.some((n) => a.includes(n))) continue;
  const out = option("out", path.join(import.meta.dirname, "🗑️generated", STYLE, `${a.split("/")[1]}-${flag("realistic") ? "realistic" : STYLE}-${flag("rest") ? "rest" : option("pose", "default")}-${mode}${flag("line") ? "-line" : ""}.svg`));
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, sheet(a));
  console.log("wrote", out);
}
