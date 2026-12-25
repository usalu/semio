/** ⚖️ Judges a picture of the editor's 3D window without a browser: where the model's colour lies in the window rectangle, and whether a first visit and its reload agree.
 * usage: bun first-visit-judge.mjs <picture.png> <x> <y> <width> <height> prints the measure and the verdict. */
import { readFileSync } from "node:fs";
import { inflateSync } from "node:zlib";

/** 🧮️ The bounds: the share of the window the model covers, the band along each edge that has to stay free of it (pixels), and how far a reload may differ (share of the window). */
export const BOUNDS = { minimum: 0.04, maximum: 0.45, edge: 6, share: 0.02, box: 0.02 };
/** 🧭️ The navigation gizmo stands in the lower right corner of the window (pixels wide and high); its coloured dots are no model. */
export const GIZMO = [90, 130];

/** 🖼️ An 8-bit RGB or RGBA PNG without interlace, which is what a browser screenshot is. */
export const decode = (bytes) => {
  let at = 8, width = 0, height = 0, channels = 0; const data = [];
  while (at < bytes.length) {
    const length = bytes.readUInt32BE(at), type = bytes.toString("ascii", at + 4, at + 8), body = bytes.subarray(at + 8, at + 8 + length);
    if (type === "IHDR") { width = body.readUInt32BE(0); height = body.readUInt32BE(4); channels = body[9] === 6 ? 4 : body[9] === 2 ? 3 : 0; if (body[8] !== 8 || !channels || body[12]) throw new Error("not an 8-bit RGB(A) PNG without interlace"); }
    if (type === "IDAT") data.push(body);
    at += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(data)), stride = width * channels, pixels = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y += 1) {
    const filter = raw[y * (stride + 1)], from = y * (stride + 1) + 1, to = y * stride;
    for (let x = 0; x < stride; x += 1) {
      const left = x >= channels ? pixels[to + x - channels] : 0, up = y ? pixels[to + x - stride] : 0, corner = y && x >= channels ? pixels[to + x - stride - channels] : 0;
      let predicted = 0;
      if (filter === 1) predicted = left; else if (filter === 2) predicted = up; else if (filter === 3) predicted = (left + up) >> 1;
      else if (filter === 4) { const p = left + up - corner, a = Math.abs(p - left), b = Math.abs(p - up), c = Math.abs(p - corner); predicted = a <= b && a <= c ? left : b <= c ? up : corner; }
      pixels[to + x] = (raw[from + x] + predicted) & 255;
    }
  }
  return { width, height, channels, pixels };
};

/** 🧱️ The wall tint of the start model: warm (red above green above blue) and neither the paper of the background nor the signal red of the status chips or the gizmo's dots. */
export const isModel = (r, g, b) => r > 130 && r < 245 && r - g >= 18 && r - g <= 70 && r - b >= 34 && g >= b - 4;

export const measure = (picture, rectangle) => {
  const image = decode(picture), [left, top, width, height] = rectangle.map(Math.round);
  let count = 0, x0 = Infinity, y0 = Infinity, x1 = -1, y1 = -1; const edges = { left: 0, right: 0, top: 0, bottom: 0 };
  for (let y = 0; y < height; y += 1) for (let x = 0; x < width; x += 1) {
    const i = ((top + y) * image.width + left + x) * image.channels;
    if (x >= width - GIZMO[0] && y >= height - GIZMO[1]) continue;
    if (!isModel(image.pixels[i], image.pixels[i + 1], image.pixels[i + 2])) continue;
    count += 1; x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
    if (x < BOUNDS.edge) edges.left += 1; if (x >= width - BOUNDS.edge) edges.right += 1; if (y < BOUNDS.edge) edges.top += 1; if (y >= height - BOUNDS.edge) edges.bottom += 1;
  }
  return { share: count / (width * height), box: count ? [x0 / width, y0 / height, x1 / width, y1 / height] : null, touches: Object.entries(edges).filter(([, pixels]) => pixels > 0).map(([side]) => side) };
};

/** ❌️ What is wrong with one view; empty when the whole model is shown. */
export const faults = ({ share, touches }) => [
  ...(share < BOUNDS.minimum ? [`the model covers ${(share * 100).toFixed(1)} % of the 3D window, under ${BOUNDS.minimum * 100} %`] : []),
  ...(share > BOUNDS.maximum ? [`the model covers ${(share * 100).toFixed(1)} % of the 3D window, over ${BOUNDS.maximum * 100} %`] : []),
  ...(touches.length ? [`the model touches the ${touches.join(" and ")} edge of the 3D window`] : []),
];

/** 🔁️ How a reload differs from the first visit; empty within the tolerance. */
export const differences = (first, again) => {
  const side = first.box && again.box ? Math.max(...first.box.map((value, index) => Math.abs(value - again.box[index]))) : 1;
  return [
    ...(Math.abs(first.share - again.share) > BOUNDS.share ? [`the share is ${(first.share * 100).toFixed(1)} % first and ${(again.share * 100).toFixed(1)} % after the reload`] : []),
    ...(side > BOUNDS.box ? [`an edge of the model moved by ${(side * 100).toFixed(1)} % of the window`] : []),
  ];
};

if (import.meta.main) {
  const [file, ...rectangle] = process.argv.slice(2);
  const found = measure(readFileSync(file), rectangle.map(Number)), wrong = faults(found);
  console.log(`${wrong.length ? "FAILED" : "ok"} share ${(found.share * 100).toFixed(2)} % box ${found.box?.map((value) => value.toFixed(3))} ${wrong.join("; ")}`);
  process.exit(wrong.length ? 1 : 0);
}
