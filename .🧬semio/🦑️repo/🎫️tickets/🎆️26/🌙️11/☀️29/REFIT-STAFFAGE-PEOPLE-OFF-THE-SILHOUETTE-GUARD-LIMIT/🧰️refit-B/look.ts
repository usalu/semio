/** 🔭️ One person in one process: look.ts <id|file.json> [share] [pngDir] prints the lines of `MR/measure.ts` (guard per scale, `validateAsset`, three-views sweep) and, for every view whose largest boundary distance uses more than `share` (default 0.75) of its limit, the clusters of `🧰️finish/where.ts` beyond 60 % of the limit with the drawn shapes and body solids next to each, and a picture of the two worst clusters of the view (drawn-only red, volume-only blue, both grey).
 * @see ../../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🧰️finish/where.ts — the clusters */
import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { clusters, edgeDistance, inside, offences, scene, tileMasks, tiles, type Offence } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️silhouette/R4-P/lib.ts";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { measureAsset, project, VIEWPOINTS } = await import(join(S, "🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"));
const { featureOf } = await import(join(S, "🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts"));
const { validateAsset } = await import(join(S, "📦️packages/🟦️typescript/🟦️.ts"));
const { authoredScales, consistency, sweep } = await import(join(S, "🧪️tests/🧊️three-views/🧰️.ts"));

const [name, shareArg, pngDir] = process.argv.slice(2) as string[];
const share = Number(shareArg ?? 0.75);
const asset = readDoc(name!).doc.asset;
const scales = [50, 100, 200, 500].filter((d) => asset.volumes?.[String(d)]?.status === "authored" && asset.representations[String(d)]?.status === "authored");
const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
let bad = 0;
const tight: [number, string][] = [];
for (const scale of scales) {
  const feature = featureOf(scale);
  const m = measureAsset(asset, scale, undefined, undefined, feature);
  const bb = m.bbox.map((b: number, k: number) => `${b.toFixed(4)}/${dims[k]}${Math.abs(b - dims[k]!) > feature ? (bad++, "!") : ""}`).join(" ");
  const vs = VIEWPOINTS.map((v: string) => `${v} ${m.views[v].iou.toFixed(4)}${m.views[v].iou < 0.92 ? (bad++, "!") : ""}/${(m.views[v].hausdorffM * 1000).toFixed(1)}mm${m.views[v].hausdorffM > 2 * feature ? (bad++, "!") : ""}`).join("  ");
  console.log(`${asset.id} 1:${scale} bbox ${bb}  ${vs}`);
  for (const v of VIEWPOINTS) if (m.views[v].hausdorffM > 2 * feature * share + 1e-9) tight.push([scale, v]);
}
console.log(`${asset.id} silhouette: ${bad === 0 ? "OK" : `${bad} failing checks`}`);
const issues = validateAsset(asset) as { code: string; path?: string; message: { en: string } }[];
console.log(`${asset.id} validate: ${issues.length} issues ${[...new Set(issues.map((i) => i.code))].join(", ")}`);
for (const issue of issues.slice(0, 8)) console.log(`   ${issue.code} ${issue.path ?? ""}: ${issue.message.en}`.slice(0, 300));
const findings = authoredScales(asset).flatMap((scale: number) => [...sweep(asset, scale), ...consistency(asset, scale)]);
console.log(`${asset.id} three-views sweep: ${findings.length} findings ${[...new Set(findings.map((f: any) => f.check))].join(", ")}`);
for (const f of findings.slice(0, 4)) console.log(`   [${f.check}] ${f.message}`.slice(0, 260));
console.log(`${asset.id} tight: ${tight.length} distance checks above ${share}`);

const crc = (buf: Buffer): number => { let c = ~0; for (const b of buf) { c ^= b; for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1)); } return ~c >>> 0; };
const chunk = (tag: string, d: Buffer): Buffer => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(tag), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([len, td, c]); };
for (const [scale, view] of tight) {
  const sc = scene(asset, scale, view);
  const limit = 2 * sc.feature * Math.min(share, 0.6);
  const all: Offence[] = [];
  let worst = 0;
  for (const t of tiles(sc)) {
    const { m, drawn, vol, width, height } = tileMasks(sc, t);
    worst = Math.max(worst, m.hausdorffM);
    if (m.hausdorffM > limit) all.push(...offences(sc, t, drawn, vol, width, height, limit));
  }
  const groups = clusters(all, 6 * sc.feature);
  console.log(`\n== 1:${scale} ${view}: largest distance ${(worst * 1000).toFixed(1)} mm, clusters above ${(limit * 1000).toFixed(2)} mm, cell ${(sc.cell * 1000).toFixed(2)} mm, ${all.length} cells in ${groups.length} clusters`);
  const png = (file: string, cx: number, cy: number, r: number): void => {
    const box = { minX: cx - r, minY: cy - r, maxX: cx + r, maxY: cy + r };
    const cell = Math.max(sc.cell / 2, (2 * r) / 700);
    const t = { core: box, box, reference: sc.reference.filter((g) => g.some((ring) => ring.some((p) => p.x > box.minX - 1 && p.x < box.maxX + 1 && p.y > box.minY - 1 && p.y < box.maxY + 1))), evaluated: sc.evaluated };
    const { drawn, vol, width, height } = tileMasks({ ...sc, cell } as never, t);
    const px = Math.max(1, Math.floor(700 / width));
    const [W, H] = [width * px, height * px];
    const raw = Buffer.alloc((W * 3 + 1) * H);
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
      const k = (height - 1 - Math.floor(y / px)) * width + Math.floor(x / px);
      const [a, b] = [drawn[k], vol[k]];
      const col = a && b ? [205, 205, 205] : a ? [235, 60, 60] : b ? [60, 90, 235] : [255, 255, 255];
      const o = y * (W * 3 + 1) + 1 + x * 3;
      raw[o] = col[0]!; raw[o + 1] = col[1]!; raw[o + 2] = col[2]!;
    }
    const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4); ihdr[8] = 8; ihdr[9] = 2;
    writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]));
  };
  groups.slice(0, 14).forEach((g, n) => {
    const top = g[0]!;
    const [x0, x1, y0, y1] = [Math.min(...g.map((o) => o.x)), Math.max(...g.map((o) => o.x)), Math.min(...g.map((o) => o.y)), Math.max(...g.map((o) => o.y))];
    const near = sc.evaluated.map((s: any) => ({ id: s.shape.id as string, bone: s.shape.bone as string, kind: `${s.shape.kind}${s.shape.solid ? `/${s.shape.solid.kind}${s.shape.solid.sweep ?? ""}` : ""}`, filled: s.closed && s.shape.filled !== false, in: s.closed && inside(top, s.rings), d: edgeDistance(top, s.rings, s.closed) })).filter((s) => s.in || s.d < 4 * sc.feature).sort((a, b) => a.d - b.d).slice(0, 6);
    const solids = (sc.solids as any[]).map((w) => {
      let best = Infinity;
      for (let i = 0; i < w.positions.length; i += 3) { const p = project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2]); best = Math.min(best, Math.hypot(p.x - top.x, p.y - top.y)); }
      return { id: w.id as string, bone: w.bone as string, d: best };
    }).sort((a, b) => a.d - b.d).slice(0, 5);
    console.log(`#${n} ${g.length} cells, worst ${(top.d * 1000).toFixed(1)} mm at (${top.x.toFixed(3)}, ${top.y.toFixed(3)}) on the ${top.side} boundary (${g.filter((o) => o.side === "drawn").length} drawn, ${g.filter((o) => o.side === "volume").length} volume), box x ${x0.toFixed(3)}..${x1.toFixed(3)} y ${y0.toFixed(3)}..${y1.toFixed(3)}`);
    console.log(`    shapes: ${near.map((s) => `${s.id}@${s.bone} ${s.kind}${s.filled ? "" : " (stroke)"}${s.in ? " in" : ""} ${(s.d * 1000).toFixed(0)}mm`).join("; ")}`);
    console.log(`    solids: ${solids.map((s) => `${s.id}@${s.bone} ${(s.d * 1000).toFixed(0)}mm`).join("; ")}`);
    if (pngDir && n < 2) { mkdirSync(pngDir, { recursive: true }); const r = Math.max(10 * sc.feature, (x1 - x0) / 2 + 5 * sc.feature, (y1 - y0) / 2 + 5 * sc.feature); const f = `${pngDir}/${asset.id}-${sc.scale}-${view}-${n}.png`; png(f, (x0 + x1) / 2, (y0 + y1) / 2, r); console.log(`    ${f} (centre ${((x0 + x1) / 2).toFixed(3)}, ${((y0 + y1) / 2).toFixed(3)}, half side ${r.toFixed(3)} m)`); }
  });
}
