/** 📏️ The extent of every drawn shape of one subject of the matrix in the three views: extent.ts <id|file.json> <scale> <part of the subject id> prints per shape and bone its x and y range in elevation, front and plan, so the shape that carries an extent finding of the gate is seen. Run it from the multiview suite folder.
 * @see ../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/gate.ts — the gate whose findings this explains */
import { join } from "node:path";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const [name, scale, part] = process.argv.slice(2) as [string, string, string];
const engine = await import(join(S, "🧪️tests", "🔭️multiview-coverage", "🧰️.ts"));
const { evaluate } = await import(join(S, "🔨️modules", "🧮️evaluation", "🟦️.ts"));
const asset = readDoc(name).doc.asset;
const subject = engine.subjects(asset, Number(scale)).find((candidate: { id: string }) => candidate.id.includes(part));
if (subject === undefined) throw new Error(`no subject holds "${part}"`);
const state = evaluate(asset, subject.query, engine.scaleSelector(Number(scale)));
console.log(subject.id);
const range = (rings: { x: number; y: number }[][], axis: "x" | "y"): string => {
  const values = rings.flat().map((p) => p[axis]);
  return values.length === 0 ? "-" : `[${Math.min(...values).toFixed(3)}, ${Math.max(...values).toFixed(3)}]`;
};
for (const view of ["elevation", "front", "plan"] as const) for (const s of state.shapes[view]) console.log(`${view.padEnd(9)} ${`${s.shape.id}@${s.shape.bone}`.padEnd(40)} ${s.shape.kind.padEnd(6)} x ${range(s.rings, "x")} y ${range(s.rings, "y")} ${s.shape.role}`);
