/** 🔠 Lettering check of the candidate document of this folder: `bun letter-corner-football-house.ts <scale,…> <en,de> [png id,…|all]` depicts every drawing per scale and language, reports every text box that touches another text box or a stroke (the method of `reports/german-drawing-audit.md`) and optionally writes a PNG per drawing, cropped to its lettering.
 * Output: `🗑️generated/corner-football-house.s<scale>.<language>.<id>.png`.
 * @see ../../reports/german-drawing-audit.md */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../../node_modules/sharp";

import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { TEXT_SLACK } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { textWidthMm } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📐️units/🟦️.ts";

type P = [number, number];
const [scales, languages, png] = process.argv.slice(2);
const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
const out = join(import.meta.dir, "🗑️generated");
mkdirSync(out, { recursive: true });

const boxOf = (t: any): P[] => {
  const w = textWidthMm(t.text, t.sizeMm, t.weight === "bold") * TEXT_SLACK;
  const x0 = t.anchor === "start" ? 0 : t.anchor === "end" ? -w : -w / 2;
  const a = ((t.rotationDeg ?? 0) * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a);
  return ([[x0, -t.sizeMm * 0.8], [x0 + w, -t.sizeMm * 0.8], [x0 + w, t.sizeMm * 0.25], [x0, t.sizeMm * 0.25]] as P[]).map(([dx, dy]) => [t.x + dx * c + dy * s, t.y - dx * s + dy * c] as P);
};
const inside = (p: P, poly: P[]): boolean => {
  let r = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]!, [xj, yj] = poly[j]!;
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) r = !r;
  }
  return r;
};
const cross = (a: P, b: P, c: P): number => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const segX = (a: P, b: P, c: P, d: P): boolean => cross(a, b, c) * cross(a, b, d) < 0 && cross(c, d, a) * cross(c, d, b) < 0;
const segHitsPoly = (a: P, b: P, poly: P[]): boolean => inside(a, poly) || inside(b, poly) || poly.some((q, i) => segX(a, b, q, poly[(i + 1) % 4]!));
const polyHit = (p: P[], q: P[]): boolean => p.some((v) => inside(v, q)) || q.some((v) => inside(v, p)) || p.some((a, i) => q.some((c, j) => segX(a, p[(i + 1) % 4]!, c, q[(j + 1) % 4]!)));
const segs = (item: any): [P, P][] => {
  const r: [P, P][] = [];
  let cur: P | undefined, start: P | undefined;
  for (const c of item.commands) {
    if (c.op === "M") cur = start = [c.x, c.y];
    else if (c.op === "Z") { if (cur && start) r.push([cur, start]); cur = start; }
    else if (cur) {
      if (c.op === "C") {
        let prev = cur;
        for (let i = 1; i <= 6; i++) {
          const t = i / 6, u = 1 - t;
          const q: P = [u * u * u * cur[0] + 3 * u * u * t * c.x1 + 3 * u * t * t * c.x2 + t * t * t * c.x, u * u * u * cur[1] + 3 * u * u * t * c.y1 + 3 * u * t * t * c.y2 + t * t * t * c.y];
          r.push([prev, q]);
          prev = q;
        }
      } else r.push([cur, [c.x, c.y]]);
      cur = [c.x, c.y];
    }
  }
  return r;
};

let findings = 0;
for (const scale of scales!.split(",").map(Number)) for (const language of languages!.split(",")) {
  for (const d of asset.representations[String(scale)].drawings as { id: string; viewpoint: string }[]) {
    const o = defaultDepictionOptions("realistic", "light-line", language as never, scale, d.viewpoint as never) as any;
    const scene = depictDrawing(asset, scale, d.id as never, { ...o, annotations: { ...o.annotations, legend: false } } as never) as any;
    const items = scene.layers.flatMap((l: any) => l.items.map((i: any) => ({ ...i, layer: l.id })));
    const own = items.filter((i: any) => i.kind === "text" && !i.id.startsWith("section:") && !i.id.includes("north"));
    const all = items.filter((i: any) => i.kind === "text");
    const paths = items.filter((i: any) => i.kind === "path" && i.stroke && ["body", "detail", "texture", "annotations"].includes(i.layer)).map((p: any) => ({ p, s: segs(p) }));
    for (const t of own) {
      const b = boxOf(t);
      for (const u of all) if (u !== t && polyHit(b, boxOf(u)) && (own.indexOf(u) < 0 || own.indexOf(u) > own.indexOf(t))) { findings++; console.log(`${scale} ${language} ${d.id}: text "${t.text}" (${t.id}) touches text "${u.text}" (${u.id})`); }
      const hits = paths.filter(({ p, s }: any) => !p.id.startsWith("text:") && s.some(([x, y]: [P, P]) => segHitsPoly(x, y, b))).map(({ p }: any) => p.id);
      if (hits.length > 0) { findings++; console.log(`${scale} ${language} ${d.id}: text "${t.text}" (${t.id}) touches ${hits.slice(0, 4).join(", ")}`); }
    }
    if (png !== undefined && (png === "all" || png.split(",").includes(d.id))) {
      const xs = all.map((t: any) => t.x), ys = all.map((t: any) => t.y);
      const x0 = Math.max(0, Math.min(...xs) - 30), x1 = Math.min(scene.widthMm, Math.max(...xs) + 30), y0 = Math.max(0, Math.min(...ys) - 15), y1 = Math.min(scene.heightMm, Math.max(...ys) + 15);
      const ppm = Math.min(10, 2000 / (x1 - x0), 1600 / (y1 - y0));
      const svg = Buffer.from(writeSvg(scene));
      const m = await sharp(svg, { density: ppm * 25.4, limitInputPixels: false }).metadata();
      const k = (m.width ?? 1) / scene.widthMm;
      const left = Math.round(x0 * k), top = Math.round(y0 * k);
      const path = join(out, `corner-football-house.s${scale}.${language}.${d.id}.png`);
      await sharp(svg, { density: ppm * 25.4, limitInputPixels: false }).flatten({ background: "#ffffff" }).extract({ left, top, width: Math.min(Math.round((x1 - x0) * k), (m.width ?? 0) - left), height: Math.min(Math.round((y1 - y0) * k), (m.height ?? 0) - top) }).png().toFile(path);
      console.log(path);
    }
  }
}
console.log(`${findings} findings`);
