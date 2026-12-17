/** ⚙️ Commits a non-default portable solver through Bitmap's public editor form. */
import { readFileSync } from "node:fs";
import { page, currentLocale } from "@semio-tech/framework-time-travel-ts/testing/state";
import { verdict } from "@semio-tech/framework-time-travel-ts/testing/report";
import { waitUntil } from "@semio-tech/framework-time-travel-ts/testing/page";
import { closePanels } from "@semio-tech/framework-time-travel-ts/testing/chrome";
import { openHistory } from "@semio-tech/framework-time-travel-ts/testing/history";
import { clickVerbRow, fillStagedArgument, readShell, submitStagedVerb, unfoldActionsRail } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import { createWfcScenario } from "../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-scenario.ts";

const cases = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as {
  solverCases: { id: string; valid: boolean; heuristic: string; kind: string; base: string | null; factor: number | null; maxAttempts: number }[];
};
const solver = cases.solverCases.find(row => row.id === "geometric" && row.valid);
if (!solver || solver.base === null || solver.factor === null) throw new Error("Missing valid portable geometric solver");
const fields = Object.entries({ heuristic: solver.heuristic, restart: solver.kind, restartBase: solver.base, restartFactor: String(solver.factor), maxAttempts: String(solver.maxAttempts) });
const labels = {
  en: `Change solver to ${solver.heuristic} with ${solver.maxAttempts} attempt(s)`,
  de: `Solver auf ${solver.heuristic} mit ${solver.maxAttempts} Versuch(en) ändern`,
};
const timeline = 106;
const command = "change-solver";

async function history() {
  const { ledger } = await readShell(page);
  return ledger.filter(row => row.id.includes("framework.history.commands␟framework.history.entry.") && !row.id.includes(".revert"));
}

async function changeSolver() {
  if (!(await openHistory())) await openHistory();
  const previous = await history();
  await closePanels();
  let selected = await clickVerbRow(page, command, true);
  if (selected === "absent") {
    await closePanels();
    await unfoldActionsRail(page);
    selected = await clickVerbRow(page, command, false);
  }
  if (!verdict("bitmap.solver.form-opens", selected === "ok", { selected })) return;
  const seated = [];
  for (const [field, value] of fields) seated.push(await fillStagedArgument(page, field, value, "__unused_live_id__"));
  if (!verdict("bitmap.solver.portable-values", seated.every((actual, index) => actual === fields[index]!.join("=")), { seated })) return;
  const submitted = await submitStagedVerb(page, command);
  if (!verdict("bitmap.solver.submit", submitted === "ok", { submitted })) return;
  await closePanels();
  if (!(await openHistory())) await openHistory();
  const label = labels[currentLocale];
  const committed = await waitUntil(history, ledger => ledger.length === previous.length + 1 && ledger.some(row => row.label.includes(label)), 20000, 175);
  verdict("bitmap.solver.committed-once", committed.ok, { previous: previous.map(row => row.label), current: committed.value.map(row => row.label) });
}

const base = createWfcScenario("bitmap");
export const timeTravelScenarioV1 = { ...base, stepNumbers: [...base.stepNumbers, timeline], order: [base.order[0]!, timeline, ...base.order.slice(1)], steps: { ...base.steps, [timeline]: changeSolver } };
