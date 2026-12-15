/** 🧪️ Prints the verdicts of the moment-balance fixture scenarios: `verdicts.ts`. */
import { momentBalanceOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
import { buildState, loadCase } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
const doc = loadCase("⚖️moment-balance");
for (const s of doc.scenarios) {
  const state = buildState(doc, s);
  console.log(s.id, JSON.stringify(momentBalanceOf(state.asset, 0, state, solveStructure(state))));
}
