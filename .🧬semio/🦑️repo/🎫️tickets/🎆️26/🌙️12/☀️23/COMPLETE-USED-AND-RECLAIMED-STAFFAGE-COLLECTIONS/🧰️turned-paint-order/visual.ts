/** 👁️ How much of a drawing looks different between the previous paint order and the current one: share of the drawn cells whose topmost look changed, per asset over every pose, view and drawing at 1:50.
 *
 * `bun visual.ts <shard> <shards> <every>` takes every `every`-th asset of the catalogue.
 */
import { VIEWS, drawings, files, itemsOf, load } from "./common.ts";

const { evaluateDrawing } = await load("🧮️evaluation/🟦️.ts");
const { depthOrder } = process.env.ORDER ? await import(process.env.ORDER) : await load("🎨️depiction/🧊️depth/🟦️.ts");
const { depthOrder: previous } = await import("./before.ts");
const [shard, shards, every] = process.argv.slice(2).map(Number) as [number, number, number];
const SIZE = 200;
function painted(items: any[], order: number[], k: number, x0: number, y0: number): Int32Array {
  const cells = new Int32Array(SIZE * SIZE).fill(-1);
  const looks = new Map<string, number>();
  for (const index of order) {
    const { shape, rings, closed } = items[index];
    if (!closed || shape.filled === false) continue;
    const key = `${shape.material ?? shape.swatch}|${shape.tone}`;
    if (!looks.has(key)) looks.set(key, looks.size);
    const look = key;
    let id = 0;
    for (let c = 0; c < look.length; c++) id = (Math.imul(id, 31) + look.charCodeAt(c)) | 0;
    for (let row = 0; row < SIZE; row++) {
      const y = y0 + (row + 0.5) / k;
      const crossings: number[] = [];
      for (const ring of rings) for (let i = 0; i < ring.length; i++) { const a = ring[i], b = ring[(i + 1) % ring.length]; if (a.y <= y !== b.y <= y) crossings.push((a.x + ((b.x - a.x) * (y - a.y)) / (b.y - a.y) - x0) * k); }
      crossings.sort((a, b) => a - b);
      for (let c = 0; c + 1 < crossings.length; c += 2) for (let col = Math.max(0, Math.ceil(crossings[c]! - 0.5)); col < SIZE && col + 0.5 <= crossings[c + 1]!; col++) cells[row * SIZE + col] = id & 0x7fffffff;
    }
  }
  return cells;
}
const paths = (await files.assetPathsFromFiles()).filter((_: unknown, i: number) => i % every === 0).filter((_: unknown, i: number) => i % shards === shard);
for (const entry of paths) {
  const loaded = await files.readStreamedAsset(entry);
  let worst = [0, ""] as [number, string], sum = 0, n = 0;
  try {
    for (const { id, styling } of await drawings(loaded)) for (const pose of loaded.asset.poses) {
      let state: any;
      try { state = evaluateDrawing(loaded.asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator: 50 } }, styling); } catch { continue; }
      for (const view of VIEWS) {
        let items: any[];
        try { items = itemsOf(state, view); } catch { continue; }
        const a = previous(state, view, items), b = depthOrder(state, view, items);
        if (a.join() === b.join()) continue;
        const points = items.flatMap((e) => e.rings.flat());
        const [x0, y0] = [Math.min(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y))];
        const k = SIZE / Math.max(Math.max(...points.map((p: any) => p.x)) - x0, Math.max(...points.map((p: any) => p.y)) - y0);
        const [p, q] = [painted(items, a, k, x0, y0), painted(items, b, k, x0, y0)];
        let drawn = 0, changed = 0;
        for (let c = 0; c < p.length; c++) if (p[c] !== -1) { drawn++; if (p[c] !== q[c]) changed++; }
        const share = drawn === 0 ? 0 : changed / drawn;
        sum += share; n++;
        if (share > worst[0]) worst = [share, `${id} ${pose.id} ${view}`];
      }
    }
  } catch (error) { console.log(`ERROR ${entry.folder}: ${(error as Error).name}`); continue; }
  console.log(`${entry.folder} views ${n} mean ${(100 * sum / Math.max(n, 1)).toFixed(1)} worst ${(100 * worst[0]).toFixed(1)} ${worst[1]}`);
}
