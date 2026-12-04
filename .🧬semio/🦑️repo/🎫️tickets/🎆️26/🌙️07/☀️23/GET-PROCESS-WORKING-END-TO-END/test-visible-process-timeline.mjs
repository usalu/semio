/** 🧪 Validate Process timeline prerequisites against a closed Actions pane. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const cases = {
  responsive: ["R0", "R1", "R2", "R3"],
  locale: ["L0", "L2", "L4"],
  "tutorial-recording": ["T0", "VT6"],
};
for (const [scenario, codes] of Object.entries(cases)) {
  const steps = JSON.parse(readFileSync(new URL(`./process-actions-${scenario}.json`, import.meta.url), "utf8"));
  for (const code of codes) {
    test(`${code} exposes the timeline before reading it`, async () => {
      const current = steps.find(step => step.name.startsWith(code + " "));
      assert.ok(current);
      const state = { k: 4, n: 4, vol: 0.174 };
      let open = false;
      const canvas = { width: 1440, height: 900, getBoundingClientRect: () => ({ top: 0, left: 0, right: 1440, bottom: 900 }) };
      const document = {
        body: { get innerText() { return open ? `4/4 ${code === "L2" ? "Schritte" : "Steps"} · 0.1740 m³` : ""; } },
        getElementById: () => ({ click() {}, innerText: "Sonne Azimut Höhe Intensität" }),
        querySelector: () => canvas,
      };
      const h = {
        ready: () => true,
        async openActionsPane() { open = true; },
        async until(condition) { const result = condition(); assert.ok(result); return result; },
        async stepsNow(condition) { assert.ok(open, "timeline is hidden"); assert.ok(condition(state)); return state; },
        ok: assert.ok,
        json: JSON.stringify,
        async panel() {},
        async stepsRows() {},
      };
      const [innerWidth, innerHeight] = ({ R1: [390, 844], R2: [834, 1112] })[code] ?? [1440, 900];
      const window = { __h: h, __responsiveState: state, __localizedVolume: state.vol };
      await runInNewContext(current.js, { document, window, innerWidth, innerHeight });
    });
  }
}
