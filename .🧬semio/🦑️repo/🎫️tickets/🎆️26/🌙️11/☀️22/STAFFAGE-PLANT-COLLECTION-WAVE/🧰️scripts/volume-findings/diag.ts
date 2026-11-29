/** 🔭 Where two scales of a plant disagree: projected body masks (non-texture, non-slender solids) of the coarse and the finer scale on one grid, per view the symmetric difference split into coarse-only and fine-only area and the extent per height band. Usage: bun diag.ts <slug>|--file <json> <coarse> <fine> [cellMm] -> text.
 * @see ../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/volumes-base.ts */
import { readFileSync } from "node:fs";
import { meshes, projectWorld, extentOf, type SolidMesh } from "../../../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/volumes-base.ts";

const [spec, ...rest] = process.argv.slice(2);
const file = spec === "--file" ? rest.shift()! : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${spec}/🔣️.json`;
const [coarse, fine, cellArg] = rest.map(Number) as [number, number, number | undefined];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const bodyOf = (d: number): SolidMesh[] => {
  const list = (asset.volumes[String(d)].body as Record<string, unknown>[]).filter((s) => s.texture !== true && s.slender !== true);
  return meshes(asset, list as never, 12);
};
const [cm, fm] = [bodyOf(coarse), bodyOf(fine)];
for (const [name, list] of [["coarse", cm], ["fine", fm]] as const) { const e = extentOf(list)!; console.log(name, "extent min", e.min.map((v) => v.toFixed(3)).join(","), "max", e.max.map((v) => v.toFixed(3)).join(",")); }
const cell = (cellArg ?? 50) / 1000;
for (const view of ["elevation", "front", "plan"] as const) {
  const proj = (list: SolidMesh[]) => list.flatMap((m) => Array.from({ length: m.indices.length / 3 }, (_, t) => [0, 1, 2].map((k) => { const i = m.indices[t * 3 + k]! * 3; return projectWorld(view, [m.world[i]!, m.world[i + 1]!, m.world[i + 2]!]); })));
  const [tc, tf] = [proj(cm), proj(fm)];
  const all = [...tc, ...tf].flat();
  const [x0, x1, y0, y1] = [Math.min(...all.map((p) => p.x)), Math.max(...all.map((p) => p.x)), Math.min(...all.map((p) => p.y)), Math.max(...all.map((p) => p.y))];
  const [w, h] = [Math.ceil((x1 - x0) / cell) + 2, Math.ceil((y1 - y0) / cell) + 2];
  const fill = (tris: { x: number; y: number }[][]): Uint8Array => {
    const mask = new Uint8Array(w * h);
    for (const [a, b, c] of tris as [typeof tris[0][0], typeof tris[0][0], typeof tris[0][0]][]) {
      const [minx, maxx, miny, maxy] = [Math.min(a.x, b.x, c.x), Math.max(a.x, b.x, c.x), Math.min(a.y, b.y, c.y), Math.max(a.y, b.y, c.y)];
      for (let j = Math.floor((miny - y0) / cell); j <= Math.floor((maxy - y0) / cell); j++) for (let i = Math.floor((minx - x0) / cell); i <= Math.floor((maxx - x0) / cell); i++) {
        const p = { x: x0 + (i + 0.5) * cell, y: y0 + (j + 0.5) * cell };
        const s = (u: typeof a, v: typeof a) => (u.x - p.x) * (v.y - p.y) - (v.x - p.x) * (u.y - p.y);
        const [d1, d2, d3] = [s(a, b), s(b, c), s(c, a)];
        if (!((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0)) && j >= 0 && j < h && i >= 0 && i < w) mask[j * w + i] = 1;
      }
    }
    return mask;
  };
  const [mc, mf] = [fill(tc), fill(tf)];
  let both = 0, only = [0, 0];
  for (let k = 0; k < mc.length; k++) { if (mc[k] && mf[k]) both++; else if (mc[k]) only[0]++; else if (mf[k]) only[1]++; }
  console.log(`\n${view}: IoU ${(both / (both + only[0] + only[1])).toFixed(3)}; coarse-only ${(only[0] * cell * cell).toFixed(2)} m2, fine-only ${(only[1] * cell * cell).toFixed(2)} m2, cell ${cell * 1000} mm; paper x ${x0.toFixed(2)}..${x1.toFixed(2)} y ${y0.toFixed(2)}..${y1.toFixed(2)}`);
  const bands = 12;
  for (let b = bands - 1; b >= 0; b--) {
    const [j0, j1] = [Math.floor((b * h) / bands), Math.floor(((b + 1) * h) / bands)];
    const span = (m: Uint8Array) => { let lo = w, hi = -1, n = 0; for (let j = j0; j < j1; j++) for (let i = 0; i < w; i++) if (m[j * w + i]) { lo = Math.min(lo, i); hi = Math.max(hi, i); n++; } return hi < 0 ? "-" : `${(x0 + lo * cell).toFixed(2)}..${(x0 + (hi + 1) * cell).toFixed(2)} fill ${(n / ((j1 - j0) * (hi - lo + 1))).toFixed(2)}`; };
    console.log(`  y ${(y0 + j0 * cell).toFixed(2)}..${(y0 + j1 * cell).toFixed(2)}  coarse ${span(mc)} | fine ${span(mf)}`);
  }
}
