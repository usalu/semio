/** [DEBUG] Mean luminance of the small screentone shape as screen and as explicit dots, PDF rasterised by MuPDF at several resolutions. */
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { screenIn, dotsIn } = await import(`${R}/🔨️modules/🎨️depiction/🎭️style/🟦️.ts`);
const { circleCommands, ringsCommands } = await import(`${R}/🔨️modules/🎨️depiction/📐️geometry/🟦️.ts`);
const { writePdf } = await import(`${R}/🔨️modules/📤️export/📕️pdf/🟦️.ts`);
const { renderPdf } = await import(`${R}/🧪️tests/🧰️support/🐍️.ts`);
const { drawingScene } = await import(`${R}/🧪️tests/🧰️support/🧰️.ts`);
const V = JSON.parse(readFileSync(`${R}/🧫️fixtures/🎭️style-paint/🔣️.json`, "utf8")).site;
const rings = [V.small.outer, ...V.small.holes].map((r: number[][]) => r.map(([x, y]) => ({ x, y })));
const w = 0.11;
const { region, edge } = screenIn(rings, 0.3, 45, w);
const ref = dotsIn(rings, 0.3, 45, () => w);
const mk = (items: any[]) => ({ ...drawingScene(), widthMm: 45, heightMm: 35, background: "#ffffff", legends: [], layers: [{ id: "fill", title: { en: "f", de: "f" }, items: items.map((i, k) => ({ kind: "path", id: `i${k}`, ...i })) }] });
const base = { commands: ringsCommands(rings, true), fill: { color: "#ffffff" } };
const screen = { commands: region, fill: { color: "#000000", screen: { spacingMm: 0.3, angleDeg: 45, radiusMm: w, origin: { x: 0, y: 0 } } } };
const dots = (list: any[]) => ({ commands: list.flatMap((d) => circleCommands(d.at, d.r)), fill: { color: "#000000" } });
const dir = mkdtempSync(join(tmpdir(), "diag-"));
const mean = (img: any) => { let s = 0; for (let i = 0; i < img.width * img.height; i++) s += (img.data ? img.data[i * 3] : 0); return s; };
for (const [name, items] of [["screen+edge", [base, screen, dots(edge)]], ["explicit", [base, dots(ref)]], ["edge-only", [base, dots(edge)]], ["screen-only", [base, screen]]] as const) {
  const f = join(dir, `${name}.pdf`);
  writeFileSync(f, writePdf([mk(items as any)]));
  for (const ppm of [20, 60]) {
    const img: any = renderPdf(f, ppm * 25.4);
    const keys = Object.keys(img);
    let sum = 0, n = 0;
    const px = img.pixels ?? img.data ?? img.samples;
    for (let i = 0; i < px.length; i += 3) { sum += px[i]; n++; }
    console.log(name, ppm, "mean R", (sum / n / 255).toFixed(4), keys.join(","));
  }
}
