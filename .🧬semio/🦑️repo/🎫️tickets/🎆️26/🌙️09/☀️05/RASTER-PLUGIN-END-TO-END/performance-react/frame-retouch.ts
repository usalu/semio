/** ⏱️ Browser time of one retouch preview frame at brush size 200 on a 1500 × 1500 layer, one kind per call. */
import { LiveRetouch } from "../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
const SIDE = 1500, SIZE = 200;
const point = (index: number): [number, number] => {
  const travelled = index * 8, lane = Math.floor(travelled / 1200) % 5, along = travelled % 1200;
  return [150 + (lane % 2 ? 1200 - along : along), 150 + lane * 160 + 20 * Math.sin(index / 9)];
};
const canvas = () => {
  const element = document.createElement("canvas");
  element.width = element.height = SIDE;
  element.style.width = "300px";
  document.body.append(element);
  return element;
};
const flush = (context: CanvasRenderingContext2D) => context.getImageData(0, 0, 1, 1);
const layer = Uint8Array.from({ length: SIDE * SIDE * 4 }, (_, at) => at % 4 === 3 ? ((at >> 2) % 97 < 8 ? 120 : 255) : ((at >> 2) * (at % 4 + 3)) & 255);
const cases = [
  { name: "clone", hardness: 0.5, retouch: { kind: "clone", offset: [3, 3] } },
  { name: "heal", hardness: 0.5, retouch: { kind: "heal", offset: [30, 20] } },
  { name: "dodge", hardness: 0.5, retouch: { kind: "dodge", range: "midtones" } },
  { name: "burn", hardness: 0.5, retouch: { kind: "burn", range: "midtones" } },
  { name: "smudge", hardness: 0.5, retouch: { kind: "smudge" } },
] as const;
const mean = (times: number[]) => +(times.reduce((sum, time) => sum + time, 0) / times.length).toFixed(2);

function run(only: number): unknown[] {
  const rows: unknown[] = [];
  const row = cases[only]!;
  for (const count of [100, 1000, 10000]) {
    const next = canvas(), context = next.getContext("2d")!, pixels = context.createImageData(SIDE, SIDE), after: number[] = [];
    const preview = new LiveRetouch(row.retouch, { size: SIZE * 16, hardness: Math.round(row.hardness * 255), strength: 255 }, { width: SIDE, height: SIDE }, layer);
    const feed = (x: number, y: number) => {
      const rect = preview.extend([Math.round(x * 16), Math.round(y * 16)]);
      if (rect) for (let line = rect.y; line < rect.y + rect.height; line++) { const from = (line * SIDE + rect.x) * 4; pixels.data.set(preview.pixels.subarray(from, from + rect.width * 4), from); }
      return rect;
    };
    for (let index = 0; index < count; index++) feed(...point(index));
    feed(150, 1350);
    context.putImageData(pixels, 0, 0);
    flush(context);
    for (let frame = 1; frame <= 40; frame++) {
      const start = performance.now();
      const changed = feed(150 + frame * 30, 1350);
      if (changed) context.putImageData(pixels, 0, 0, changed.x, changed.y, changed.width, changed.height);
      flush(context);
      after.push(performance.now() - start);
    }
    next.remove();
    rows.push(`${row.name} ${count}: ${mean(after)} (max ${Math.max(...after).toFixed(1)})`);
  }
  return rows;
}

/** 📺️ How far the browser's own 8-bit compositing of a layer canvas over an opaque one lies from exact arithmetic. */
function display(): Record<string, number> {
  const worst: Record<string, number> = {};
  const size = 256, top = new ImageData(size, size), below = new ImageData(size, size);
  for (let at = 0; at < size * size; at++) {
    top.data.set([(at * 7) & 255, (at * 13) & 255, (at >> 8) & 255, (at >> 4) & 255], at * 4);
    below.data.set([at & 255, (at >> 8) & 255, 200, 255], at * 4);
  }
  for (const blend of ["source-over", "multiply", "screen"] as const) for (const opacity of [1, 0.5]) {
    const under = document.createElement("canvas"), over = document.createElement("canvas");
    under.width = under.height = over.width = over.height = size;
    over.getContext("2d")!.putImageData(top, 0, 0);
    const context = under.getContext("2d", { willReadFrequently: true })!;
    context.putImageData(below, 0, 0);
    context.globalAlpha = opacity;
    context.globalCompositeOperation = blend;
    context.drawImage(over, 0, 0);
    const out = context.getImageData(0, 0, size, size).data;
    let most = 0;
    for (let at = 0; at < out.length; at += 4) {
      const alpha = (top.data[at + 3]! / 255) * opacity;
      for (let c = 0; c < 3; c++) {
        const d = below.data[at + c]!, t = top.data[at + c]!, mixed = blend === "multiply" ? (d * t) / 255 : blend === "screen" ? d + t - (d * t) / 255 : t;
        most = Math.max(most, Math.abs(out[at + c]! - Math.round(d + (mixed - d) * alpha)));
      }
    }
    worst[`${blend} ${opacity}`] = most;
  }
  return worst;
}
(globalThis as unknown as { display: typeof display }).display = display;
(globalThis as unknown as { run: typeof run }).run = run;
