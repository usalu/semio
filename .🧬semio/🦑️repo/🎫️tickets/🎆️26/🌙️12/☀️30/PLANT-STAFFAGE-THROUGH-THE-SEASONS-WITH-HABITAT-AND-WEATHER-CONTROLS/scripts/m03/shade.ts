/** 🎨️ Shaded sketch of stages of a season file through the real transform, in seconds: `node shade.ts <asset> <season.json> <scale> <elevation|front|plan|axonometric> <out.png> <stage>[@progress[@snow|drought|frost]] …` rasterises every triangle of the seasoned body with a depth buffer in its daylight colour, lit from the upper left, one tile a state. No outlines and no print rules: it does not replace the season preview. (After the sketcher of m15.)
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts — the transform */
import { readFileSync, writeSync } from "node:fs";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { seasonedAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts";
import { copyMesh, repeatMaps } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { readPlant, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, view, out, ...states] = process.argv.slice(2);
const say = (text: string): void => void writeSync(2, `${(performance.now() / 1000).toFixed(1)}s ${text}\n`);
process.on("SIGTERM", () => { say("cut off by SIGTERM"); process.exit(143); });
const plant = readPlant(id!);
const season = JSON.parse(readFileSync(file!, "utf8")).season;
const quality = qualityOf(plant.asset);
const { heightM, widthM, depthM } = plant.asset.dimensions;
const reach = Math.max(widthM, depthM) * 0.62 + 0.3;
const flatten = (q: Vec): [number, number, number] => (view === "front" ? [-q[2], q[1], q[0]] : view === "plan" ? [q[0], -q[2], q[1]] : view === "axonometric" ? [0.87 * q[0] - 0.5 * q[2], q[1] * 0.82 + 0.29 * q[0] + 0.5 * q[2], q[2] * 0.87 + 0.5 * q[0] - 0.4 * q[1]] : [q[0], q[1], q[2]]);
const [x0, x1] = view === "axonometric" ? [-reach * 1.4, reach * 1.4] : [-reach, reach];
const [y0, y1] = view === "plan" ? [-reach, reach] : view === "axonometric" ? [-reach, heightM * 0.82 + reach] : [-0.3, heightM + 0.3];
const k = Math.min(520, 1500 / Math.max(x1 - x0, y1 - y0));
const [tileW, tileH] = [Math.ceil((x1 - x0) * k), Math.ceil((y1 - y0) * k)];
const [w, h] = [tileW * states.length, tileH];
const pixels = new Uint8Array(w * h * 3);
for (let i = 0; i < pixels.length; i += 3) [pixels[i], pixels[i + 1], pixels[i + 2]] = [245, 241, 227];
const depth = new Float32Array(w * h).fill(-Infinity);
states.forEach((state, tile) => {
  const [stage, progress = "0.5", weather = ""] = state.split("@");
  const made = seasonedAsset(plant.asset, season, { stage: stage!, progress: Number(progress), snow: weather === "snow" ? 1 : 0, drought: weather === "drought" ? 1 : 0, frost: weather === "frost" ? 1 : 0 });
  const colour = new Map(made.materials.map((m) => [m.id, (m as { colour?: string }).colour ?? season.colours[m.id] ?? "#888888"]));
  const body = (made.volumes[`${Number(scaleText) as Scale}`] as { body: readonly VolumeSolid[] }).body;
  let faces = 0;
  for (const solid of body) {
    const frame = plant.frames[solid.bone]!;
    const rgb = (colour.get(solid.material) ?? "#888888").match(/[0-9a-f]{2}/giu)!.map((hex) => parseInt(hex, 16));
    const { positions, indices } = copyMesh(solid, quality);
    for (const { a, b } of solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat)) {
      const v: Vec[] = [];
      for (let i = 0; i < positions.length; i += 3) v.push(world(frame, [0, 1, 2].map((d) => a[3 * d]! * positions[i]! + a[3 * d + 1]! * positions[i + 1]! + a[3 * d + 2]! * positions[i + 2]! + b[d]!) as unknown as Vec));
      for (let i = 0; i < indices.length; i += 3) {
        const p = [v[indices[i]!]!, v[indices[i + 1]!]!, v[indices[i + 2]!]!];
        const [e, f] = [[p[1]![0] - p[0]![0], p[1]![1] - p[0]![1], p[1]![2] - p[0]![2]], [p[2]![0] - p[0]![0], p[2]![1] - p[0]![1], p[2]![2] - p[0]![2]]];
        const n = [e[1]! * f[2]! - e[2]! * f[1]!, e[2]! * f[0]! - e[0]! * f[2]!, e[0]! * f[1]! - e[1]! * f[0]!];
        const light = 0.68 + 0.32 * Math.abs((-0.4 * n[0]! + 0.8 * n[1]! + 0.45 * n[2]!) / (Math.hypot(n[0]!, n[1]!, n[2]!) || 1));
        const [c0, c1, c2] = rgb.map((x) => Math.round(x * light)) as [number, number, number];
        const s = p.map((q) => flatten(q));
        const ax = (s[0]![0] - x0) * k, ay = (y1 - s[0]![1]) * k, az = s[0]![2];
        const bx = (s[1]![0] - x0) * k, by = (y1 - s[1]![1]) * k, bz = s[1]![2];
        const cx = (s[2]![0] - x0) * k, cy = (y1 - s[2]![1]) * k, cz = s[2]![2];
        const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        const minX = Math.max(0, Math.floor(Math.min(ax, bx, cx))), maxX = Math.min(tileW - 1, Math.ceil(Math.max(ax, bx, cx)));
        const minY = Math.max(0, Math.floor(Math.min(ay, by, cy))), maxY = Math.min(tileH - 1, Math.ceil(Math.max(ay, by, cy)));
        const tiny = maxX - minX <= 1 && maxY - minY <= 1;
        const inverse = Math.abs(area) < 1e-9 ? 0 : 1 / area;
        faces++;
        for (let y = minY; y <= maxY; y++) for (let x = minX; x <= maxX; x++) {
          const px = x + 0.5, py = y + 0.5;
          let u = ((bx - px) * (cy - py) - (by - py) * (cx - px)) * inverse;
          let t = ((cx - px) * (ay - py) - (cy - py) * (ax - px)) * inverse;
          if (inverse === 0 || u < -0.02 || t < -0.02 || 1 - u - t < -0.02) { if (!tiny) continue; u = 1 / 3; t = 1 / 3; }
          const z = u * az + t * bz + (1 - u - t) * cz;
          const at = y * w + tile * tileW + x;
          if (z <= depth[at]!) continue;
          depth[at] = z;
          pixels[at * 3] = c0; pixels[at * 3 + 1] = c1; pixels[at * 3 + 2] = c2;
        }
      }
    }
  }
  say(`${state}: ${body.length} solids, ${faces} faces`);
});
const { default: sharp } = (await import("sharp")) as { default: (input: Uint8Array, options: object) => { png(): { toFile(path: string): Promise<unknown> } } };
await sharp(pixels, { raw: { width: w, height: h, channels: 3 } }).png().toFile(out!);
say(`${out} ${w}x${h}`);
