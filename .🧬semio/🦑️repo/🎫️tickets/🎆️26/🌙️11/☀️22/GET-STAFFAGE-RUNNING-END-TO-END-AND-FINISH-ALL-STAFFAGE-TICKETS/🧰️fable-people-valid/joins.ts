/** 🤝️ Lets the ink of two outlines join where the gap between them is too narrow to print: every pair of shapes that the print rules find closer than the smallest printable gap (at the nominal scale of its band or at an end of its declared range, in any named pose) takes pens that are heavier by half the gap each, rounded up to a hundredth of a millimetre, as a draughtsman lets two lines that cannot be kept apart run into one. Findings are measured again after every round (at most six), because a firmer line may meet a third shape. Prints the pens as JSON lines `{"scale", "id", "penMm"}` for `apply_pens.py` and, on stderr, what is left; exit code 1 when a narrow gap is left.
 * Usage: bun joins.ts <asset document json>
 * @see ../🧰️fable-people-poses/pens.ts — the same decision for parts that are too thin */
import { readFileSync } from "node:fs";
import { validateRanges } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

type Json = any;
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset as Json;
const scales = Object.keys(asset.representations).filter((d) => asset.representations[d].status === "authored");
const VIEWS = ["elevation", "front", "plan"] as const;

/** 🕳️ The pairs with a narrow gap: scale, the two shapes and the least gap in paper millimetres any finding gives. */
function narrow(): Map<string, number> {
  const out = new Map<string, number>();
  const note = (d: string, pair: string, mm: number): void => void out.set(`${d} ${pair}`, Math.min(out.get(`${d} ${pair}`) ?? Infinity, mm));
  for (const i of validateRanges(asset as never, DEFAULT_PRINT_PROFILE) as readonly Json[]) {
    const found = /The gap of (\S+) is ([\d.]+) mm/.exec(i.message.en);
    const d = /representations\.(\d+)/.exec(i.path)?.[1];
    if (found && d !== undefined) note(d, found[1]!, Number(found[2]));
  }
  for (const d of scales) for (const v of ((measureSuitability(asset as never, asset.representations[d] as never, Number(d), DEFAULT_PRINT_PROFILE) as Json).violations ?? []) as Json[]) if (v.check === "gap") note(d, (v.shapes as string[]).join("+"), v.measuredMm);
  return out;
}

const pens = new Map<string, number>();
let left = narrow();
const first = new Map(left);
for (let round = 0; left.size > 0 && round < 6; round++) {
  const raise = new Map<string, number>();
  for (const [key, mm] of left) {
    const [d, pair] = key.split(" ") as [string, string];
    if (pair === "negative-space") continue;
    for (const id of pair.split("+")) raise.set(`${d} ${id}`, Math.max(raise.get(`${d} ${id}`) ?? 0, mm / 2 + 0.003));
  }
  if (raise.size === 0) break;
  for (const [key, by] of raise) {
    const [d, id] = key.split(" ") as [string, string];
    for (const view of VIEWS) for (const shape of asset.representations[d].geometry[view] as Json[]) if (shape.id === id) {
      const pen = shape.penMm ?? asset.representations[d].pens[shape.role] ?? 0;
      const at = pens.get(key);
      shape.penMm = Math.max(at ?? 0, Math.ceil((pen + by) * 100 - 1e-9) / 100);
      pens.set(key, shape.penMm);
    }
    for (const view of VIEWS) for (const shape of asset.representations[d].geometry[view] as Json[]) if (shape.id === id) shape.penMm = pens.get(key);
  }
  left = narrow();
}
for (const [key, penMm] of pens) console.log(JSON.stringify({ scale: key.split(" ")[0], id: key.split(" ")[1], penMm }));
for (const [key, mm] of first) console.error(`1:${key}: gap ${mm.toFixed(3)} mm before`);
for (const [key, mm] of left) console.error(`LEFT 1:${key}: gap ${mm.toFixed(3)} mm`);
console.error(`${asset.id}: ${pens.size} outline(s) set, ${left.size} narrow gap(s) left`);
process.exit(left.size > 0 ? 1 : 0);
