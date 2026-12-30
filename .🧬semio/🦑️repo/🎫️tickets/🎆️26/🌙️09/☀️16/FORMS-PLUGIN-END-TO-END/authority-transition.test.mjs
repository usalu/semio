import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import test from "node:test";

const contract = JSON.parse(await readFile(new URL("./authority-transition.json", import.meta.url), "utf8"));
function step(state, event) {
  const [action, value] = event.split(":");
  switch (action) {
    case "request": state.target = value; state.replacement = null; return true;
    case "shield": if (!state.target) return false; state.shielded = true; return true;
    case "save": state.persisted = true; return true;
    case "save-failed": state.persisted = false; return true;
    case "abort": if (state.closing) return false; state.target = null; state.shielded = false; return true;
    case "begin-close": if (!state.shielded || !state.persisted) return false; state.closing = true; return true;
    case "cancel-restore": if (!state.closing) return false; state.restorePending = false; return true;
    case "retire": if (!state.closing || state.restorePending) return false; state.retired = true; return true;
    case "open": if (!state.retired || value !== state.target) return false; state.replacement = value; return true;
    case "expose": if (!state.shielded || !state.retired || state.restorePending || state.replacement !== state.target) return false; state.visible = state.target; state.target = null; state.shielded = false; return true;
    default: throw new Error("unknown transition event");
  }
}
for (const scenario of contract.cases) test(scenario.name, () => {
  const state = structuredClone(contract.initial);
  const rejects = [];
  scenario.events.forEach((event, index) => { if (!step(state, event)) rejects.push(index); });
  assert.deepEqual(rejects, scenario.rejects);
  assert.equal(state.visible, scenario.visible);
});
