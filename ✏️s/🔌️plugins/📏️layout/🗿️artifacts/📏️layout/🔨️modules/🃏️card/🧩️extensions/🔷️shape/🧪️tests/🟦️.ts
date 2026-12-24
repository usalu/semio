import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { createCanvas, type SKRSContext2D } from "@napi-rs/canvas";
import sharp from "sharp";
import { test } from "bun:test";
import cases from "../🧫️fixtures/🔣️cases.json";

const [W, H] = [160, 120] as const;
const SCALE = 3;
const FILL = "#3b82f6";
const INK = "#1e293b";
const folder = process.env.SEMIO_CARD_SVG;

type Draw = (context: SKRSContext2D) => void;
type Point = readonly [number, number];

const trace = (context: SKRSContext2D, points: readonly Point[], closed: boolean) => {
  context.beginPath();
  points.forEach(([x, y], index) => (index ? context.lineTo(x, y) : context.moveTo(x, y)));
  if (closed) context.closePath();
};

const paint = (context: SKRSContext2D, width: number, fill = FILL) => {
  context.fillStyle = fill;
  context.fill();
  if (width > 0) {
    context.lineWidth = width;
    context.strokeStyle = INK;
    context.stroke();
  }
};

const ring = (count: number, radius: Point, reach: (index: number) => number = () => 1): Point[] =>
  Array.from({ length: count }, (_, index) => {
    const angle = (index / count) * Math.PI * 2 - Math.PI / 2;
    return [W / 2 + Math.cos(angle) * radius[0] * reach(index), H / 2 + Math.sin(angle) * radius[1] * reach(index)] as const;
  });

const line = (from: Point, to: Point, width: number, cap: CanvasLineCap = "butt", dash: number[] = []): Draw => (context) => {
  trace(context, [from, to], false);
  Object.assign(context, { lineWidth: width, strokeStyle: INK, lineCap: cap });
  context.setLineDash(dash);
  context.stroke();
};

const triangle = (context: SKRSContext2D, tip: Point, base: Point, half: number) => {
  const length = Math.hypot(tip[0] - base[0], tip[1] - base[1]);
  const normal = [(-(tip[1] - base[1]) / length) * half, ((tip[0] - base[0]) / length) * half] as const;
  trace(context, [tip, [base[0] + normal[0], base[1] + normal[1]], [base[0] - normal[0], base[1] - normal[1]]], true);
  context.fillStyle = INK;
  context.fill();
};

const oracles: Record<string, Draw> = {
  default: (context) => {
    context.beginPath();
    context.ellipse(W / 2, H / 2, (W - 1) / 2, (H - 1) / 2, 0, 0, Math.PI * 2);
    paint(context, 1);
  },
  "dashed rounded rectangle": (context) => {
    context.beginPath();
    context.roundRect(2, 2, W - 4, H - 4, 20);
    context.lineJoin = "round";
    context.fillStyle = FILL;
    context.fill();
    context.beginPath();
    context.moveTo(22, 2);
    context.lineTo(W - 22, 2);
    context.arcTo(W - 2, 2, W - 2, 22, 20);
    context.lineTo(W - 2, H - 22);
    context.arcTo(W - 2, H - 2, W - 22, H - 2, 20);
    context.lineTo(22, H - 2);
    context.arcTo(2, H - 2, 2, H - 22, 20);
    context.lineTo(2, 22);
    context.arcTo(2, 2, 22, 2, 20);
    context.closePath();
    context.setLineDash([6, 6]);
    Object.assign(context, { lineWidth: 4, strokeStyle: INK });
    context.stroke();
  },
  hexagon: (context) => {
    trace(context, ring(6, [(W - 1) / 2, (H - 1) / 2]), true);
    context.lineJoin = "round";
    paint(context, 1, "#22c55e");
  },
  "regular pentagon": (context) => {
    trace(context, ring(5, [(H - 6) / 2, (H - 6) / 2]), true);
    context.lineJoin = "round";
    paint(context, 6);
  },
  "bevelled star": (context) => {
    trace(context, ring(10, [(W - 10) / 2, (H - 10) / 2], (index) => (index % 2 ? 0.4 : 1)), true);
    context.lineJoin = "bevel";
    paint(context, 10);
  },
  "four radii": (context) => {
    context.beginPath();
    context.roundRect(0, 0, W, H, [8, 32, 0, 48]);
    paint(context, 0);
  },
  "horizontal line": line([0, H / 2], [W, H / 2], 4),
  "vertical line": line([W / 2, 5], [W / 2, H - 5], 10, "round"),
  "dotted line": line([3, H / 2], [W - 3, H / 2], 6, "round", [0.5, 12]),
  arrow: (context) => {
    line([0, H / 2], [W - 15, H / 2], 4)(context);
    triangle(context, [W, H / 2], [W - 20, H / 2], 10);
  },
};

const pixels = async (svg: string, margin: number) => {
  const sized = svg.replace(/width="([^"]*)" height="([^"]*)" viewBox="[^"]*"/, (_, width: string, height: string) => {
    const [w, h] = [Number(width) + 2 * margin, Number(height) + 2 * margin];
    return `width="${w * SCALE}" height="${h * SCALE}" viewBox="${-margin} ${-margin} ${w} ${h}"`;
  });
  return sharp(Buffer.from(sized)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
};

test.skipIf(!folder)("librsvg renders every shape like Skia draws it natively", async () => {
  const failures: string[] = [];
  for (const [name, draw] of Object.entries(oracles)) {
    assert.ok(name in cases, name);
    const own = await pixels(readFileSync(`${folder}/shape ${name}.svg`, "utf8"), 0);
    const canvas = createCanvas(W * SCALE, H * SCALE);
    const context = canvas.getContext("2d");
    context.scale(SCALE, SCALE);
    draw(context);
    const theirs = context.getImageData(0, 0, W * SCALE, H * SCALE).data;
    let wrong = 0;
    for (let at = 0; at < own.data.length; at += 4) if (Math.abs(own.data[at + 3]! - theirs[at + 3]!) > 96 || (theirs[at + 3]! > 250 && Math.abs(own.data[at]! - theirs[at]!) > 48)) wrong++;
    if (wrong / (own.data.length / 4) >= 0.002) failures.push(`${name}: ${wrong}`);
  }
  assert.deepEqual(failures, []);
});

test.skipIf(!folder)("no shape paints outside its card", async () => {
  const margin = 24;
  const failures: string[] = [];
  const names = readdirSync(folder!).filter((file) => file.startsWith("shape ") && file.endsWith(".svg"));
  assert.ok(names.length >= Object.keys(cases).length, `${names.length}`);
  for (const name of names) {
    const source = readFileSync(`${folder}/${name}`, "utf8");
    const { data, info } = await pixels(source, margin);
    const edge = margin * SCALE;
    let outside = 0;
    for (let y = 0; y < info.height; y++)
      for (let x = 0; x < info.width; x++)
        if ((x < edge - 1 || y < edge - 1 || x > info.width - edge || y > info.height - edge) && data[(y * info.width + x) * 4 + 3]! > 32) outside++;
    if (outside) failures.push(`${name}: ${outside}`);
  }
  assert.deepEqual(failures, []);
}, 120_000);
