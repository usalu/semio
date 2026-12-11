/** 🔡 Checks the lettering of every drawing of the candidate in both languages: `bun lettering-street-court-house.ts [50,100,200,500] [drawing id]` depicts each drawing in English and German, counts its texts and reports every text whose box (rotated, shrunk by 0.1 mm) touches another text or a stroke of the drawing (walls, fittings, door arcs, hatches, dimension lines, the cut lines of the sections), and every German text with a decimal dot or English text with a decimal comma.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { TEXT_SLACK } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧱️canvas/🟦️.ts";
import { textWidthMm } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📐️units/🟦️.ts";

type P = readonly [number, number];
type Item = { kind: string; id: string; x: number; y: number; text: string; sizeMm: number; anchor: string; weight?: string; rotationDeg?: number; commands: { op: string; x: number; y: number; x1: number; y1: number; x2: number; y2: number }[]; stroke?: { dashMm?: number[] }; fill?: unknown };

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scales = (process.argv[2] ?? "50,100,200,500").split(",").map(Number);
const only = process.argv[3];
const SHRINK = 0.1;

function boxOf(t: Item): P[] {
  const w = textWidthMm(t.text, t.sizeMm, t.weight === "bold") * TEXT_SLACK;
  const x0 = t.anchor === "start" ? 0 : t.anchor === "end" ? -w : -w / 2;
  const a = ((t.rotationDeg ?? 0) * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return ([[x0 + SHRINK, -t.sizeMm * 0.74 + SHRINK], [x0 + w - SHRINK, -t.sizeMm * 0.74 + SHRINK], [x0 + w - SHRINK, t.sizeMm * 0.05 - SHRINK], [x0 + SHRINK, t.sizeMm * 0.05 - SHRINK]] as P[]).map(([dx, dy]) => [t.x + dx * c + dy * s, t.y - dx * s + dy * c] as P);
}
const inside = (p: P, poly: readonly P[]): boolean => {
  let r = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]!;
    const [xj, yj] = poly[j]!;
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) r = !r;
  }
  return r;
};
const cross = (a: P, b: P, c: P): number => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const segX = (a: P, b: P, c: P, d: P): boolean => cross(a, b, c) * cross(a, b, d) < 0 && cross(c, d, a) * cross(c, d, b) < 0;
const segHits = (a: P, b: P, poly: readonly P[]): boolean => inside(a, poly) || inside(b, poly) || poly.some((q, i) => segX(a, b, q, poly[(i + 1) % 4]!));
const polyHit = (p: readonly P[], q: readonly P[]): boolean => p.some((v) => inside(v, q)) || q.some((v) => inside(v, p)) || p.some((a, i) => q.some((c, j) => segX(a, p[(i + 1) % 4]!, c, q[(j + 1) % 4]!)));
function segsOf(item: Item): [P, P][] {
  const r: [P, P][] = [];
  let cur: P | undefined;
  let start: P | undefined;
  for (const c of item.commands) {
    if (c.op === "M") cur = start = [c.x, c.y];
    else if (c.op === "Z") {
      if (cur && start) r.push([cur, start]);
      cur = start;
    } else if (cur) {
      if (c.op === "C") {
        let prev = cur;
        for (let i = 1; i <= 6; i++) {
          const t = i / 6;
          const u = 1 - t;
          const q: P = [u * u * u * cur[0] + 3 * u * u * t * c.x1 + 3 * u * t * t * c.x2 + t * t * t * c.x, u * u * u * cur[1] + 3 * u * u * t * c.y1 + 3 * u * t * t * c.y2 + t * t * t * c.y];
          r.push([prev, q]);
          prev = q;
        }
      } else r.push([cur, [c.x, c.y]]);
      cur = [c.x, c.y];
    }
  }
  return r;
}

let findings = 0;
for (const scale of scales) {
  for (const drawing of asset.representations[String(scale)].drawings as { id: string }[]) {
    if (only !== undefined && drawing.id !== only) continue;
    const counts: string[] = [];
    for (const language of ["en", "de"] as const) {
      const { viewpoint: _v, scale: _s, representation: _r, ...options } = defaultDepictionOptions("realistic", "light-line" as never, language, scale) as Record<string, unknown>;
      const scene = depictDrawing(asset as never, scale, drawing.id as never, { ...options, annotations: { ...(options.annotations as object), legend: false } } as never) as unknown as { layers: { id: string; items: Item[] }[] };
      const items = scene.layers.flatMap((layer) => layer.items.map((item) => ({ ...item, layer: layer.id })));
      const texts = items.filter((i) => i.kind === "text" && (i.id.startsWith("text:") || i.id.startsWith("section:")));
      const own = texts.filter((t) => t.id.startsWith("text:"));
      const strokes = items.filter((i) => i.kind === "path" && i.stroke !== undefined).map((p) => ({ p, s: segsOf(p) }));
      counts.push(`${language} ${own.length}`);
      const say = (what: string): void => {
        findings++;
        console.log(`1:${scale} ${drawing.id} ${language}: ${what}`);
      };
      for (const [n, t] of texts.entries()) {
        const b = boxOf(t);
        if (t.id.startsWith("text:")) {
          if (language === "de" && /\d\.\d/.test(t.text) && !/^\d\.\d( |$)/.test(t.text)) say(`decimal dot in German "${t.text}" (${t.id})`);
          if (language === "en" && /\d,\d/.test(t.text)) say(`decimal comma in English "${t.text}" (${t.id})`);
        }
        for (const u of texts.slice(n + 1)) if ((t.id.startsWith("text:") || u.id.startsWith("text:")) && polyHit(b, boxOf(u))) say(`"${t.text}" (${t.id}) touches text "${u.text}" (${u.id})`);
        if (!t.id.startsWith("text:")) continue;
        const hits = strokes.filter(({ s }) => s.some(([x, y]) => segHits(x, y, b))).map(({ p }) => p.id);
        if (hits.length > 0) say(`"${t.text}" (${t.id}) touches ${[...new Set(hits)].slice(0, 4).join(", ")}${hits.length > 4 ? ` (+${hits.length - 4})` : ""}`);
      }
    }
    console.log(`1:${scale} ${drawing.id}: texts ${counts.join(", ")}`);
  }
}
console.log(findings === 0 ? "LETTERING CLEAN" : `LETTERING FINDINGS ${findings}`);
