/** ⏱️ Browser time of one brush preview frame at brush size 200 on a 1500 × 1500 canvas: the former path strokes against the live stroke. */
import { LiveStroke } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🟦️.ts";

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
const passes = (hardness: number) => hardness >= 1 ? [{ width: SIZE, alpha: 1 }] : Array.from({ length: 6 }, (_, ring) => ({ width: Math.max(0.5, SIZE * (1 - (1 - hardness) * (ring / 5))), alpha: 1 / (6 - ring) }));

/** 🕰️ The former `paintStrokePreview` colour branch. */
function former(context: CanvasRenderingContext2D, path: [number, number][], from: number, hardness: number, clip: CanvasImageSource | null): void {
  context.lineCap = "round";
  context.lineJoin = "round";
  context.strokeStyle = "#000000";
  for (const pass of passes(hardness)) {
    context.lineWidth = pass.width;
    context.globalAlpha = pass.alpha;
    context.beginPath();
    context.moveTo(path[from]![0], path[from]![1]);
    for (let index = from; index < path.length; index++) context.lineTo(path[index]![0], path[index]![1]);
    context.stroke();
  }
  context.globalAlpha = 1;
  if (clip) { context.globalCompositeOperation = "destination-in"; context.drawImage(clip, 0, 0); context.globalCompositeOperation = "source-over"; }
}

const picture = canvas();
picture.getContext("2d")!.fillRect(0, 0, SIDE, SIDE);
const selection = new Uint8Array(SIDE * SIDE).fill(200);
const cases = [
  { name: "hard brush", hardness: 1, clip: false },
  { name: "soft brush", hardness: 0, clip: false },
  { name: "selected soft brush", hardness: 0, clip: true },
];
const mean = (times: number[]) => +(times.reduce((sum, time) => sum + time, 0) / times.length).toFixed(2);

function run(): unknown[] {
  const rows: unknown[] = [];
  for (const row of cases) for (const count of [100, 1000, 10000]) {
    const path = Array.from({ length: count }, (_, index) => point(index));
    const whole = row.hardness < 1 || row.clip;
    const old = canvas(), oldContext = old.getContext("2d")!, before: number[] = [];
    former(oldContext, path, 0, row.hardness, null);
    flush(oldContext);
    for (let frame = 0; frame < (count === 10000 ? 8 : 20); frame++) {
      path.push(point(count + frame));
      const start = performance.now();
      if (whole) oldContext.clearRect(0, 0, SIDE, SIDE);
      former(oldContext, path, whole ? 0 : path.length - 2, row.hardness, row.clip ? picture : null);
      flush(oldContext);
      before.push(performance.now() - start);
    }
    old.remove();
    const next = canvas(), context = next.getContext("2d")!, pixels = context.createImageData(SIDE, SIDE), after: number[] = [];
    const stroke = new LiveStroke({ width: SIDE, height: SIDE, size: SIZE, hardness: row.hardness, opacity: 1, selection: row.clip ? selection : undefined, ink: { kind: "color", color: [0, 0, 0] } }, pixels.data);
    for (let index = 0; index < count; index++) stroke.extend(point(index));
    stroke.takeChanged();
    stroke.extend([150, 1350]);
    stroke.takeChanged();
    flush(context);
    for (let frame = 1; frame <= 60; frame++) {
      const start = performance.now();
      stroke.extend([150 + frame * 16, 1350]);
      const changed = stroke.takeChanged();
      if (changed) context.putImageData(pixels, 0, 0, changed.x, changed.y, changed.width, changed.height);
      flush(context);
      after.push(performance.now() - start);
    }
    next.remove();
    rows.push({ case: row.name, points: count, before: mean(before), after: mean(after) });
  }
  return rows;
}
(globalThis as unknown as { run: typeof run }).run = run;
