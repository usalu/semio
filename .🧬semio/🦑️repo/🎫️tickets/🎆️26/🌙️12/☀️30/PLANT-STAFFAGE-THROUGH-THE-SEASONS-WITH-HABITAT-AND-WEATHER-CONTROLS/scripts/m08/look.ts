/** 👀️ A quick look at the bodies of a season file, in seconds and without the drawing pipeline: `node look.ts <asset> <season.json> <scale> <out.png> [views csv] [stages csv|all] [progress csv] [snow] [drought] [frost] [tile px]` rasterises the seasoned solids of every stage (the same bodies the engine makes) with a depth buffer, flat daylight colours, a simple light and dark edges where the depth jumps, one row per view. It shows what is there, how large and in which colour; the authored line drawings come only from the season preview.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts — `seasonedAsset` */
import { readFileSync, writeFileSync } from "node:fs";
import { crc32, deflateSync } from "node:zlib";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { seasonedAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts";
import { copyMesh, repeatMaps } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { readPlant, type Scale } from "../kit/🟦️.ts";

const [id, file, scaleText, out, viewsText = "elevation", stagesText = "all", progressText = "0.5", snow = "0", drought = "0", frost = "0", tileText = "720"] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const groups = id === "shrub-rose" ? { wood: ["rose-cane"], foliage: ["rose-leaf"] } : {};
const plant = readPlant(id!, groups);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const quality = { chordM: 0.004 * (scale / 50), minSegments: 8, maxSegments: 20 };
const views = viewsText.split(",");
const stages = stagesText === "all" ? season.stages.map((s) => s.stage) : stagesText.split(",");
const progresses = progressText.split(",").map(Number);
const tile = Number(tileText);
const cells = stages.flatMap((stage) => progresses.map((progress) => ({ stage, progress })));
const [W, H] = [tile * cells.length, tile * views.length];
const rgb = new Uint8Array(W * H * 3).fill(0);
const depth = new Float32Array(W * H).fill(-Infinity);
const span = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM, plant.asset.dimensions.heightM) * 1.22;
const k = tile / span;
const height = plant.asset.dimensions.heightM;
const paper = [245, 242, 228];
for (let i = 0; i < W * H; i++) rgb.set(paper, i * 3);
const hex = (c: string): number[] => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const light = [0.35, 0.8, 0.48];
const project: Record<string, (p: number[]) => [number, number, number]> = {
  elevation: (p) => [tile / 2 + p[0]! * k, tile * 0.93 - p[1]! * k, p[2]!],
  front: (p) => [tile / 2 - p[2]! * k, tile * 0.93 - p[1]! * k, p[0]!],
  plan: (p) => [tile / 2 + p[0]! * k, tile / 2 + p[2]! * k, p[1]!],
  axonometric: (p) => { const [x, z] = [(p[0]! - p[2]!) * 0.7071, (p[0]! + p[2]!) * 0.7071]; return [tile / 2 + x * k * 0.92, tile * 0.86 - (p[1]! * 0.8165 - z * 0.5774 * 0.7071) * k * 0.92, z * 0.8165 + p[1]! * 0.5774]; },
};
cells.forEach((cell, column) => {
  const asset = seasonedAsset(plant.asset, season, { stage: cell.stage, progress: cell.progress, snow: Number(snow), drought: Number(drought), frost: Number(frost) });
  const colour = new Map(asset.materials.map((m) => [m.id, hex(m.colour ?? "#808080")]));
  const volume = asset.volumes[`${scale}`];
  const body: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
  views.forEach((view, row) => {
    const [ox, oy] = [column * tile, row * tile];
    for (const solid of body) {
      const frame = plant.frames[solid.bone]!;
      const base = colour.get(solid.material) ?? [128, 128, 128];
      const mesh = solid.kind === "polyhedron" ? (() => { const { translation = [0, 0, 0], rotation = [0, 0, 0, 1], scale: s = [1, 1, 1] } = solid.transform ?? {}; const [qx, qy, qz, qw] = rotation; return { positions: solid.vertices.flatMap((v) => { const [a, b, c] = [v[0] * s[0]!, v[1] * s[1]!, v[2] * s[2]!]; const [tx, ty, tz] = [2 * (qy! * c - qz! * b), 2 * (qz! * a - qx! * c), 2 * (qx! * b - qy! * a)]; return [a + qw! * tx + qy! * tz - qz! * ty + translation[0]!, b + qw! * ty + qz! * tx - qx! * tz + translation[1]!, c + qw! * tz + qx! * ty - qy! * tx + translation[2]!]; }), indices: solid.triangles.flat() }; })() : copyMesh(solid, quality);
      const copies = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
      for (const { a, b } of copies) {
        const world: number[][] = [];
        for (let i = 0; i < mesh.positions.length; i += 3) {
          const l = [0, 1, 2].map((d) => a[3 * d]! * mesh.positions[i]! + a[3 * d + 1]! * mesh.positions[i + 1]! + a[3 * d + 2]! * mesh.positions[i + 2]! + b[d]!);
          world.push([0, 1, 2].map((d) => frame.o[d]! + frame.u[d]! * l[0]! + frame.v[d]! * l[1]! + frame.w[d]! * l[2]!));
        }
        const screen = world.map((p) => project[view]!(p));
        for (let t = 0; t < mesh.indices.length; t += 3) {
          const [i0, i1, i2] = [mesh.indices[t]!, mesh.indices[t + 1]!, mesh.indices[t + 2]!];
          const [p0, p1, p2] = [world[i0]!, world[i1]!, world[i2]!];
          const n = [(p1[1]! - p0[1]!) * (p2[2]! - p0[2]!) - (p1[2]! - p0[2]!) * (p2[1]! - p0[1]!), (p1[2]! - p0[2]!) * (p2[0]! - p0[0]!) - (p1[0]! - p0[0]!) * (p2[2]! - p0[2]!), (p1[0]! - p0[0]!) * (p2[1]! - p0[1]!) - (p1[1]! - p0[1]!) * (p2[0]! - p0[0]!)];
          const nl = Math.hypot(n[0]!, n[1]!, n[2]!) || 1;
          const shade = 0.74 + 0.26 * Math.abs((n[0]! * light[0]! + n[1]! * light[1]! + n[2]! * light[2]!) / nl);
          const [a0, a1, a2] = [screen[i0]!, screen[i1]!, screen[i2]!];
          const [x0, x1, y0, y1] = [Math.max(0, Math.floor(Math.min(a0[0], a1[0], a2[0]))), Math.min(tile - 1, Math.ceil(Math.max(a0[0], a1[0], a2[0]))), Math.max(0, Math.floor(Math.min(a0[1], a1[1], a2[1]))), Math.min(tile - 1, Math.ceil(Math.max(a0[1], a1[1], a2[1])))];
          const area = (a1[0] - a0[0]) * (a2[1] - a0[1]) - (a1[1] - a0[1]) * (a2[0] - a0[0]);
          const thin = Math.abs(area) < 0.6 || x1 - x0 < 2 || y1 - y0 < 2;
          const put = (x: number, y: number, z: number): void => { const at = (oy + y) * W + ox + x; if (z > depth[at]!) { depth[at] = z; rgb[at * 3] = base[0]! * shade; rgb[at * 3 + 1] = base[1]! * shade; rgb[at * 3 + 2] = base[2]! * shade; } };
          if (thin) { for (const [u, v] of [[a0, a1], [a1, a2], [a2, a0]] as const) { const steps = Math.max(1, Math.ceil(Math.max(Math.abs(v[0] - u[0]), Math.abs(v[1] - u[1])))); for (let s = 0; s <= steps; s++) { const f = s / steps; const [x, y] = [Math.round(u[0] + (v[0] - u[0]) * f), Math.round(u[1] + (v[1] - u[1]) * f)]; if (x >= 0 && x < tile && y >= 0 && y < tile) put(x, y, u[2] + (v[2] - u[2]) * f); } } continue; }
          for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
            const w0 = ((a1[0] - x) * (a2[1] - y) - (a1[1] - y) * (a2[0] - x)) / area;
            const w1 = ((a2[0] - x) * (a0[1] - y) - (a2[1] - y) * (a0[0] - x)) / area;
            const w2 = 1 - w0 - w1;
            if (w0 >= -0.001 && w1 >= -0.001 && w2 >= -0.001) put(x, y, w0 * a0[2] + w1 * a1[2] + w2 * a2[2]);
          }
        }
      }
    }
  });
});
const edge = new Uint8Array(W * H);
const jump = span * 0.012;
for (let y = 1; y < H - 1; y++) for (let x = 1; x < W - 1; x++) { const at = y * W + x; const d = depth[at]!; if (d === -Infinity) continue; for (const o of [at - 1, at + 1, at - W, at + W]) if (depth[o]! < d - jump) { edge[at] = 1; break; } }
for (let i = 0; i < W * H; i++) if (edge[i]) for (let c = 0; c < 3; c++) rgb[i * 3 + c] = rgb[i * 3 + c]! * 0.45;
const raw = Buffer.alloc((W * 3 + 1) * H);
for (let y = 0; y < H; y++) { raw[y * (W * 3 + 1)] = 0; Buffer.from(rgb.buffer, y * W * 3, W * 3).copy(raw, y * (W * 3 + 1) + 1); }
const chunk = (type: string, data: Buffer): Buffer => { const head = Buffer.alloc(8); head.writeUInt32BE(data.length, 0); head.write(type, 4, "latin1"); const tail = Buffer.alloc(4); tail.writeUInt32BE(crc32(Buffer.concat([Buffer.from(type, "latin1"), data])) >>> 0, 0); return Buffer.concat([head, data, tail]); };
const header = Buffer.alloc(13); header.writeUInt32BE(W, 0); header.writeUInt32BE(H, 4); header.set([8, 2, 0, 0, 0], 8);
writeFileSync(out!, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]));
console.log(out, `${W}x${H}`, cells.map((c) => `${c.stage}@${c.progress}`).join(" | "));
