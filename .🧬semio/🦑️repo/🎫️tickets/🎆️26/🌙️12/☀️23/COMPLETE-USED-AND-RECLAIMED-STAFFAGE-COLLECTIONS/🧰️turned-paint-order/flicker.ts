/** 🎞️ Flicker check over every clip of the given assets: a pair of covering shapes that changes its order and changes back within `SPAN` frames counts once. `bun flicker.ts <slug…>`, prints the previous module (`before.ts`) and the current one. */
import { drawings, evaluate, files, itemsOf, load } from "./common.ts";

const { depthOrder } = process.env.ORDER ? await import(process.env.ORDER) : await load("🎨️depiction/🧊️depth/🟦️.ts");
const { depthOrder: previous } = await import("./before.ts");
const FPS = 30;
const SAMPLES = 24;
const inside = (rings: any[], x: number, y: number): boolean => {
  let odd = false;
  for (const ring of rings) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) if (ring[i].y > y !== ring[j].y > y && x < ring[i].x + ((y - ring[i].y) * (ring[j].x - ring[i].x)) / (ring[j].y - ring[i].y)) odd = !odd;
  return odd;
};
/** 🫱️ Whether two drawn shapes share visible area: at least four of the sample points of their common box lie in both. */
function covers(p: any, a: number[], q: any, b: number[]): number {
  const [x0, y0, x1, y1] = [Math.max(a[0]!, b[0]!), Math.max(a[1]!, b[1]!), Math.min(a[2]!, b[2]!), Math.min(a[3]!, b[3]!)];
  if (x1 <= x0 || y1 <= y0) return 0;
  let hits = 0;
  for (let i = 0; i < SAMPLES; i++) for (let j = 0; j < SAMPLES; j++) { const x = x0 + ((x1 - x0) * (i + 0.5)) / SAMPLES, y = y0 + ((y1 - y0) * (j + 0.5)) / SAMPLES; if (inside(p.rings, x, y) && inside(q.rings, x, y)) hits++; }
  return hits < 4 ? 0 : (hits / (SAMPLES * SAMPLES)) * (x1 - x0) * (y1 - y0);
}
const SPAN = 3;
for (const slug of process.argv.slice(2)) {
  const loaded = (await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded[0];
  const { asset } = loaded;
  for (const { id, styling } of (await drawings(loaded)).filter((d) => process.env.STYLES?.split(",").includes(d.id) ?? true)) {
    if (styling !== undefined && styling.rendition.representations["50"] === undefined) continue;
    for (const clip of asset.clips.filter((c: any) => process.env.CLIPS?.split(",").includes(c.id) ?? true)) {
      const frames = Math.floor(clip.durationS * FPS);
      const history = new Map<string, number[]>();
      for (let frame = 0; frame <= frames; frame++) {
        const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: Math.min(frame / FPS, clip.durationS) }, { kind: "scale", scale: { denominator: 50 } }, styling);
        for (const view of ["elevation", "front", "plan"] as const) {
          const items = itemsOf(state, view);
          const boxes = items.map((e: any) => { const p = e.rings.flat(); return [Math.min(...p.map((q: any) => q.x)), Math.min(...p.map((q: any) => q.y)), Math.max(...p.map((q: any) => q.x)), Math.max(...p.map((q: any) => q.y))]; });
          [previous, depthOrder].forEach((order, which) => {
            const rank = new Array<number>(items.length);
            order(state, view, items).forEach((index: number, position: number) => (rank[index] = position));
            for (let i = 0; i < items.length; i++)
              for (let j = i + 1; j < items.length; j++) {
                const a = boxes[i]!, b = boxes[j]!;
                const area = covers(items[i], a, items[j], b);
                if (area === 0) continue;
                const key = `${which} ${view} ${items[i].shape.id} ${items[j].shape.id}`;
                const over = rank[i]! > rank[j]! ? 1 : 0;
                const known = history.get(key);
                if (known === undefined) history.set(key, [over, frame, -1, 0, 0]);
                else if (known[0] !== over) { if (process.env.DEBUG && which === 1 && known[2] !== -1 && frame - known[2]! <= SPAN) console.log("  flip", clip.id, frame, key); if (known[2] !== -1 && frame - known[2]! <= SPAN) { known[3]!++; known[4] = Math.max(known[4]!, area); } history.set(key, [over, known[1]!, frame, known[3]!, known[4]!]); }
              }
          });
        }
      }
      const count = [0, 1].map((which) => [...history].filter(([key]) => key.startsWith(`${which} `)).reduce((sum, [, v]) => sum + v[3]!, 0));
      const worst = [0, 1].map((which) => Math.max(0, ...[...history].filter(([key]) => key.startsWith(`${which} `)).map(([, v]) => v[4]!)) * 1e4);
      console.log(`${slug} ${id} ${clip.id}: flickers before ${count[0]} (${worst[0]!.toFixed(0)} cm2) after ${count[1]} (${worst[1]!.toFixed(0)} cm2)`);
    }
  }
}
