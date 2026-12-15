/** 🕳️ Where the ink gaps of a drawing are too narrow: `bun gaps.ts <asset document json> <band denominator> <requested denominator>` repeats the gap loop of `measureSuitability` at the requested scale and prints per pose and viewpoint every pair of shapes whose ink gap is below the print profile, with the gap, the place on paper, and of each shape its kind, bone, pen and paper box; the worst pose of each pair comes first.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts — `measureSuitability`, whose gap loop this repeats */
import { readFileSync } from "node:fs";
import { PLANAR_VIEWPOINTS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { outlineRuns, prepare, sourceOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { pointInside } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, GAP_SEARCH_MM, gapsBetween, type PaperShape } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [file, band, requested] = process.argv.slice(2);
const { asset } = JSON.parse(readFileSync(file!, "utf8")) as { asset: Asset };
const k = 1000 / Number(requested);
const rows: { key: string; gap: number; line: string }[] = [];
for (const pose of asset.poses.filter((p) => !p.key)) {
  const state = evaluateDrawing(asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator: Number(band) as never } });
  const source = sourceOf(state);
  for (const viewpoint of PLANAR_VIEWPOINTS) {
    const prepared = prepare(state, viewpoint, source, k);
    const filled = prepared.filter((p) => p.closed && p.shape.filled && p.shape.role !== "ground");
    const byId = new Map(prepared.map((p) => [p.shape.id, p]));
    const grouped = new Map<string, { rings: (readonly { readonly x: number; readonly y: number }[])[]; penMm: number }>();
    for (const { p, run } of outlineRuns(prepared, true)) {
      if (p.shape.role === "ground") continue;
      let entry = grouped.get(p.shape.id);
      if (entry === undefined) grouped.set(p.shape.id, (entry = { rings: [], penMm: p.weightMm }));
      entry.rings.push(run.closed && run.points.length > 2 ? [...run.points, run.points[0]!] : run.points);
    }
    const paper: PaperShape[] = [...grouped.entries()].map(([id, v]) => ({ id, rings: v.rings, closed: false, penMm: v.penMm }));
    for (const gap of gapsBetween(paper, GAP_SEARCH_MM)) {
      const [pa, pb] = [byId.get(gap.a), byId.get(gap.b)];
      if (pa === undefined || pb === undefined) continue;
      if (pa.shape.bone !== pb.shape.bone || pa.shape.z !== pb.shape.z || !pa.closed || !pb.closed || !pa.shape.filled || !pb.shape.filled) continue;
      if (pa.box.minX <= pb.box.maxX && pb.box.minX <= pa.box.maxX && pa.box.minY <= pb.box.maxY && pb.box.minY <= pa.box.maxY) continue;
      if (filled.some((f) => pointInside(gap.at, f.rings))) continue;
      if (gap.gapMm >= DEFAULT_PRINT_PROFILE.minGapMm - 1e-9) continue;
      const box = (p: typeof pa): string => `${p.shape.kind} bone ${p.shape.bone} pen ${p.weightMm} box x ${p.box.minX.toFixed(3)}…${p.box.maxX.toFixed(3)} y ${p.box.minY.toFixed(3)}…${p.box.maxY.toFixed(3)}`;
      rows.push({ key: [gap.a, gap.b].sort().join("+"), gap: gap.gapMm, line: `${pose.id} ${viewpoint}: ${gap.a}+${gap.b} gap ${gap.gapMm.toFixed(3)} mm (centres ${gap.centreMm.toFixed(3)}) at ${gap.at.x.toFixed(3)}, ${gap.at.y.toFixed(3)} | ${gap.a}: ${box(pa)} | ${gap.b}: ${box(pb)}` });
    }
  }
}
rows.sort((a, b) => a.key.localeCompare(b.key) || a.gap - b.gap);
for (const row of rows) console.log(row.line);
console.log(`${rows.length} narrow gap(s) of 1:${band} at 1:${requested}`);
