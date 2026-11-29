/** 🪡️ The hand-written refit of one person of lane REFIT-A: refit.ts <id> [--in file] [--out file] applies the ops of `ops/<id>.json` in order and prints what each did; without `--out` nothing is written. A second run on its own result changes nothing.
 *
 * Ops (`scale` is the representation key, `views` defaults to the three views):
 * - `{ "op": "loft", scale, solid, id?, like?, views?, dz?, z? }`: the drawn shape `id` (default: the id of the solid) becomes the body solid itself in every named view: a `loft` shape on the bone of the solid that carries the sections of a `loft` solid, or the sections that state a `capsule` (the two spheres up to their tangent circles) or an `ellipsoid` (sixteen sections along its third axis). The paint of the shape stays. A view that does not draw the id gets the shape with the paint of `like` (material and tone of the solid where `like` is of another material) (a shape id of that view, else of another view; default: the id itself in another view), `dz` above it in the depth order (default -0.0005); `z` per view overrides and is required where the view does not draw `like`.
 * - `{ "op": "trace", scale, view, solids, id?, bone?, like?, dz?, z? }`: for bodies no loft states (a revolved, extruded or boxed part, a polyhedron, or several solids one shape draws): the shape `id` (default: the first solid) of ONE view becomes a plate on the bone (a profile swept 0.004 mm at the middle depth of the solids, on the bone plane that faces the view) whose outline is exactly the union of the projected solids in the default pose (simplified to a twentieth of the smallest feature); new shapes as for `loft`.
 * - `{ "op": "discs", scale, solid, id?, views?, z? }`: a body of revolution about the lateral axis of its bone (a hub on its axle) is drawn in every view as the lengths of its profile, one disc of the radius of each length swept across that length (a cone in steps of a quarter of the smallest feature, at most four), as the hub of `wheelchair-user` is; the shape `id` gives way and its paint, `z` per view where the view did not draw it.
 * - `{ "op": "set", scale, view, id, bone?, set }`, `{ "op": "remove", scale, view, id, bone? }`: a correction of single fields (null removes a field) or the removal of a shape.
 * - `{ "op": "add", scale, view, after, shape }`: a new shape after the shape `after`.
 * - `{ "op": "note", scale, key, en, de }`: a sentence appended to a decision of the representation.
 * @see ../../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🧰️finish/wheelchair.ts — the cure this follows */
import { parseArgs } from "node:util";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readDoc, writeDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

import { applyOp } from "./ops.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { in: { type: "string" }, out: { type: "string" }, ops: { type: "string" } } });
const name = positionals[0]!;
const read = readDoc(values.in ?? name);
const asset = read.doc.asset;
const ops = JSON.parse(readFileSync(values.ops ?? join(import.meta.dir, "ops", `${name}.json`), "utf8")) as any[];
let failed = false;
for (const o of ops) {
  try {
    console.log(applyOp(asset, o));
  } catch (error) {
    failed = true;
    console.log(`REFUSED ${JSON.stringify(o).slice(0, 160)}: ${(error as Error).message}`);
  }
}
if (failed) process.exit(1);
if (values.out !== undefined) console.log(writeDoc(read, values.out) ? `written ${values.out}` : "unchanged");
