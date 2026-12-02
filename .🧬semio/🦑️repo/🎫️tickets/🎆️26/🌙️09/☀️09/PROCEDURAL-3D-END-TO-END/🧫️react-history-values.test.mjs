import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";

const source = readFileSync(new URL("./react-journey-probe.mjs", import.meta.url), "utf8");
const expression = source.match(/detail\.valuesOk = (.*);/)?.[1];
const evaluate = new Function("detail", "baseFx", "editedFx", "widget", "baseValue", "edited", "editValue", `return ${expression}`);
const cases = JSON.parse(readFileSync(new URL("./🧫️react-history-values.json", import.meta.url), "utf8"));

test("history document values match the requested edit", () => {
  for (const c of cases) {
    const detail = { valueAfterEdit: c.committed, valueAfterUndo: c.undo, valueAfterRedo: c.redo };
    expect(evaluate(detail, { height: c.baseline }, { height: c.committed }, "height", String(c.baseline), c.requested, { reached: c.reached })).toBe(c.expected);
  }
});
