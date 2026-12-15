/** 🖊️ Lets the outline carry a part that is too thin to print: every filled shape that the print rules find below the smallest printable feature (at the nominal scale of its band, at an end of its declared range, or in a named pose) takes a `penMm` that is heavier by what is missing, rounded up to a hundredth of a millimetre, in the three views of its scale, as a draughtsman draws a thin part with a firmer line. Findings are measured again after every round (at most four). The silhouette guard is measured in every pose that is no key pose before and after for the scales that changed: a row that passed and now fails ends the run without a file (exit code 2). Only the shapes that take a pen are rewritten in the text of the file.
 * Usage: bun pens.ts <asset json> <out json> [<base asset json>]: with a base file only the shapes that are thinner than in the base take a pen (the findings a file had before belong to another lane).
 * Exit code 0: written (or nothing to do, the copy is the file), 1: print findings on thin features remain, 2: a guard row got worse.
 * @see ../🧰️fable-print-refit/person-pushing-bicycle.py the same decision taken by hand for two forearms */
import { readFileSync, writeFileSync } from "node:fs";
import { validateRanges } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { apply, like, span, type Span } from "../🧰️fable-plant-poses/splice.ts";

type Json = any;
const [input, output] = process.argv.slice(2) as [string, string];
const text = readFileSync(input, "utf8");
const asset = JSON.parse(text).asset as Json;
const scales = Object.keys(asset.representations).filter((d) => asset.representations[d].status === "authored" && asset.representations[d].geometry !== undefined);
const poses = (asset.poses as Json[]).filter((pose) => pose.key !== true).map((pose) => pose.id as string);

/** 🔬 The filled shapes below the smallest printable feature: scale, shape and the least width in paper millimetres any finding gives. */
function thin(): Map<string, number> {
  const out = new Map<string, number>();
  const note = (d: string, id: string, mm: number): void => void out.set(`${d} ${id}`, Math.min(out.get(`${d} ${id}`) ?? Infinity, mm));
  for (const i of validateRanges(asset as never, DEFAULT_PRINT_PROFILE) as readonly Json[]) {
    const found = /The feature of (\S+) is ([\d.]+) mm/.exec(i.message.en);
    const d = /representations\.(\d+)/.exec(i.path)?.[1];
    if (found && d !== undefined) note(d, found[1]!, Number(found[2]));
  }
  for (const d of scales) for (const v of ((measureSuitability(asset as never, asset.representations[d] as never, Number(d), DEFAULT_PRINT_PROFILE) as Json).violations ?? []) as Json[]) if (v.check === "feature") for (const id of v.shapes as string[]) note(d, id, v.measuredMm);
  return out;
}

/** 📏 The failing rows of the guard at the given scales, as `scale pose`. */
function failing(only: readonly string[]): Set<string> {
  const out = new Set<string>();
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  for (const d of only) {
    const feature = featureOf(Number(d) as never);
    for (const pose of poses) {
      const m = measureAsset(asset as never, Number(d), pose, undefined, feature);
      const ok = (pose !== asset.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature)) && VIEWPOINTS.every((v) => m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature);
      if (!ok) out.add(`${d} ${pose}`);
    }
  }
  return out;
}

const base = process.argv[4];
const old = new Map<string, number>(base === undefined ? [] : (() => { const mine = asset.representations; asset.representations = JSON.parse(readFileSync(base, "utf8")).asset.representations; const found = thin(); asset.representations = mine; return found; })());
const fresh = (found: Map<string, number>): Map<string, number> => new Map([...found].filter(([key, mm]) => !(mm >= (old.get(key) ?? Infinity) - 5e-4)));
const first = fresh(thin());
const touched = [...new Set([...first.keys()].map((key) => key.split(" ")[0]!))];
const before = failing(touched);
const pens = new Map<string, number>();
let left = first;
for (let round = 0; left.size > 0 && round < 4; round++) {
  for (const [key, mm] of left) {
    const [d, id] = key.split(" ") as [string, string];
    for (const view of VIEWPOINTS) for (const shape of asset.representations[d].geometry[view] as Json[]) if (shape.id === id) {
      const pen = shape.penMm ?? asset.representations[d].pens[shape.role] ?? 0;
      shape.penMm = Math.ceil((pen + DEFAULT_PRINT_PROFILE.minFeatureMm - mm + 0.004) * 100 - 1e-9) / 100;
      pens.set(`${d} ${view} ${id}`, shape.penMm);
    }
  }
  left = fresh(thin());
}
for (const [key, mm] of first) console.log(`1:${key.replace(" ", " ")}: ${mm.toFixed(3)} mm before, outline now ${[...pens].filter(([k]) => k.startsWith(`${key.split(" ")[0]} `) && k.endsWith(` ${key.split(" ")[1]}`)).map(([k, v]) => `${k.split(" ")[1]} ${v.toFixed(2)} mm`).join(", ") || "unchanged (no shape of that name)"}`);
for (const [key, mm] of left) console.log(`LEFT 1:${key}: ${mm.toFixed(3)} mm`);
const worse = [...failing(touched)].filter((row) => !before.has(row));
for (const row of worse) console.log(`WORSE 1:${row}: the guard row passed before the pens and fails with them`);
if (worse.length > 0) process.exit(2);
const root = span(text, 0, ["asset"]).start;
const edits: (Span & { text: string })[] = [];
for (const key of pens.keys()) {
  const [d, view, id] = key.split(" ") as [string, string, string];
  const at = (asset.representations[d].geometry[view] as Json[]).findIndex((shape) => shape.id === id);
  const place = span(text, root, ["representations", d, "geometry", view, at]);
  edits.push({ ...place, text: like(text, place, asset.representations[d].geometry[view][at]) });
}
const out = apply(text, edits);
if (JSON.stringify(JSON.parse(out).asset) !== JSON.stringify(asset)) throw new Error("the rewritten text is not the rewritten asset");
writeFileSync(output, out);
console.log(`${asset.id}: ${pens.size} outline(s) set, ${left.size} thin feature(s) left`);
process.exit(left.size > 0 ? 1 : 0);
