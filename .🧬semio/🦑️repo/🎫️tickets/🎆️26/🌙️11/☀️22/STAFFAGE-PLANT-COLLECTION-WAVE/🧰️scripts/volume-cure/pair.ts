/** 🔬 Where the body of a coarse scale and of the next finer one disagree, measured as `volumes-cross-scale` does (same solids, drawings, cell of a quarter feature, agreed pockets, both boundary directions): per view IoU, the boundary distance p95 with its limit and the share of far outline cells, and a PNG (grey both, red coarse only, blue fine only, yellow far coarse outline, green far fine outline). Usage: bun pair.ts <slug>|--file <asset json> <coarse> [png folder] -> text.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VOLUME_LIMITS, authoredVolumes, compareGroups, featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { Mask, VIEWPOINTS, agreedPockets, boundaryOf, distanceField, drawnFor, referenceOf, worldSolids, type Group, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const d = Number(args[0]);
const out = args[1];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const volumes = authoredVolumes(asset as never) as readonly { denominator: number }[];
const finer = [...volumes].filter((v) => v.denominator < d).sort((a, b) => b.denominator - a.denominator)[0]!;
const pose = asset.presentation.defaultPose;
const stateOf = (n: number) => evaluate(asset as never, { kind: "pose", pose }, { kind: "scale", scale: { denominator: n } } as never);
const [sc, sf] = [stateOf(d), stateOf(finer.denominator)];
const [coarse, fine] = [(worldSolids(asset as never, sc.bones as never, d, "body") as readonly World[]).filter((w) => w.texture !== true), (worldSolids(asset as never, sf.bones as never, finer.denominator, "body") as readonly World[]).filter((w) => w.texture !== true)];
const feature = featureOf(d as never, VOLUME_LIMITS.minFeatureMm);
const cell = feature / 4;
const drawnGroups = (state: typeof sc, view: string): readonly Group[] => (state.shapes[view as never] as readonly { shape: { role: string; filled?: boolean }; rings: Group; closed: boolean }[]).filter((i) => i.closed && i.shape.filled !== false && ["body", "detail", "glazing"].includes(i.shape.role)).map((i) => i.rings);
const png = (w: number, h: number, rgb: Uint8Array): Buffer => {
  const crc = (b: Buffer): number => { let c = ~0; for (const x of b) { c ^= x; for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1)); } return ~c >>> 0; };
  const chunk = (t: string, data: Buffer): Buffer => { const body = Buffer.concat([Buffer.from(t), data]); const o = Buffer.alloc(8 + data.length + 4); o.writeUInt32BE(data.length, 0); body.copy(o, 4); o.writeUInt32BE(crc(body), 8 + data.length); return o; };
  const head = Buffer.alloc(13); head.writeUInt32BE(w, 0); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 2;
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let j = 0; j < h; j++) Buffer.from(rgb.buffer, j * w * 3, w * 3).copy(raw, j * (w * 3 + 1) + 1);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
};
for (const view of VIEWPOINTS) {
  const pair = compareGroups(drawnGroups(sc, view), drawnGroups(sf, view), feature);
  const limitM = Math.max(VOLUME_LIMITS.crossDistanceFeatures * feature, pair.p95M + VOLUME_LIMITS.crossDistancePlus2DFeatures * feature);
  const ga = referenceOf(view, coarse, undefined, drawnFor(asset as never, sc as never, view, d)).cut;
  const gb = referenceOf(view, fine, undefined, drawnFor(asset as never, sf as never, view, finer.denominator)).cut;
  const frame = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
  for (const g of [...ga, ...gb]) for (const r of g) for (const p of r) { frame.minX = Math.min(frame.minX, p.x); frame.maxX = Math.max(frame.maxX, p.x); frame.minY = Math.min(frame.minY, p.y); frame.maxY = Math.max(frame.maxY, p.y); }
  const m = Math.ceil((limitM + 2 * feature) / cell) * cell;
  const box = { minX: frame.minX - m, minY: frame.minY - m, maxX: frame.maxX + m, maxY: frame.maxY + m };
  const [a, b] = [new Mask(box, cell), new Mask(box, cell)];
  for (const g of ga) a.fill(g, true);
  for (const g of gb) b.fill(g, true);
  a.seal(); b.seal();
  const [w, h] = [a.width, a.height];
  const [fa, fb] = agreedPockets(a.cells, b.cells, w, h, (4 * feature / cell) ** 2);
  const [ba, bb] = [boundaryOf(fa, w, h), boundaryOf(fb, w, h)];
  const [da, db] = [distanceField(ba, w, h), distanceField(bb, w, h)];
  const dist: number[] = [];
  const lim2 = (limitM / cell) ** 2;
  let [farA, farB, nA, nB, both, either] = [0, 0, 0, 0, 0, 0];
  const far = new Uint8Array(w * h);
  for (let k = 0; k < w * h; k++) {
    both += fa[k]! & fb[k]!; either += fa[k]! | fb[k]!;
    if (ba[k]) { nA++; dist.push(Math.sqrt(db[k]!)); if (db[k]! > lim2) { farA++; far[k] = 1; } }
    if (bb[k]) { nB++; dist.push(Math.sqrt(da[k]!)); if (da[k]! > lim2) { farB++; far[k] = 2; } }
  }
  dist.sort((x, y) => x - y);
  const q = (f: number) => (dist[Math.min(dist.length - 1, Math.floor(f * dist.length))]! * cell * 1000).toFixed(0);
  console.log(`${asset.id} 1:${d} vs 1:${finer.denominator} ${view}: iou ${(both / either).toFixed(3)}, p50 ${q(0.5)} p80 ${q(0.8)} p90 ${q(0.9)} p95 ${q(0.95)} mm, limit ${(limitM * 1000).toFixed(1)} mm (2D p95 ${(pair.p95M * 1000).toFixed(1)}), far coarse outline ${farA}/${nA} (${((100 * farA) / nA).toFixed(1)} %), far fine outline ${farB}/${nB} (${((100 * farB) / nB).toFixed(1)} %), far share ${((100 * (farA + farB)) / (nA + nB)).toFixed(1)} % (must be below 5)`);
  if (out === undefined) continue;
  mkdirSync(out, { recursive: true });
  const s = Math.max(1, Math.ceil(Math.max(w, h) / 1800));
  const [pw, ph] = [Math.ceil(w / s), Math.ceil(h / s)];
  const rgb = new Uint8Array(pw * ph * 3).fill(255);
  const mark = Math.max(1, Math.round(3 * s));
  for (let j = 0; j < ph; j++) for (let i = 0; i < pw; i++) {
    let [na, nb] = [0, 0];
    for (let y = j * s; y < Math.min(h, (j + 1) * s); y++) for (let x = i * s; x < Math.min(w, (i + 1) * s); x++) { na += fa[y * w + x]!; nb += fb[y * w + x]!; }
    const o = ((ph - 1 - j) * pw + i) * 3;
    const c = na && nb ? [190, 190, 190] : na ? [235, 90, 80] : nb ? [80, 120, 235] : [255, 255, 255];
    rgb[o] = c[0]!; rgb[o + 1] = c[1]!; rgb[o + 2] = c[2]!;
  }
  for (let k = 0; k < w * h; k++) if (far[k]) {
    const [x, y] = [k % w, Math.floor(k / w)];
    for (let dy = -mark; dy <= mark; dy += s) for (let dx = -mark; dx <= mark; dx += s) {
      const [i, j] = [Math.floor((x + dx) / s), Math.floor((y + dy) / s)];
      if (i < 0 || j < 0 || i >= pw || j >= ph) continue;
      const o = ((ph - 1 - j) * pw + i) * 3;
      const c = far[k] === 1 ? [250, 200, 0] : [0, 160, 60];
      rgb[o] = c[0]!; rgb[o + 1] = c[1]!; rgb[o + 2] = c[2]!;
    }
  }
  writeFileSync(`${out}/${asset.id}.${d}.${view}.png`, png(pw, ph, rgb));
}
