/** 🪡️ The hand-written refit of one person of lane REFIT-D: refit.ts <id> --ops <ops.json> [--in file] [--out file] applies the ops in order (`ops.ts`: those of lane A, `prism` and `dimensions`) and prints what each did; without `--out` nothing is written. A second run on its own result changes nothing.
 * @see ../🧰️refit-A/refit.ts — the ops */
import { parseArgs } from "node:util";
import { readFileSync } from "node:fs";
import { readDoc, writeDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { applyOp } from "./ops.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { in: { type: "string" }, out: { type: "string" }, ops: { type: "string" } } });
const read = readDoc(values.in ?? positionals[0]!);
let failed = false;
for (const o of JSON.parse(readFileSync(values.ops!, "utf8")) as any[]) {
  try {
    console.log(applyOp(read.doc.asset, o));
  } catch (error) {
    failed = true;
    console.log(`REFUSED ${JSON.stringify(o).slice(0, 160)}: ${(error as Error).message}`);
  }
}
if (failed) process.exit(1);
if (values.out !== undefined) console.log(writeDoc(read, values.out) ? `written ${values.out}` : "unchanged");
