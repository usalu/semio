import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
const source = readFileSync(new URL("./wfc-browser-scenario.ts", import.meta.url), "utf8");
const match = source.match(/export function pausedIncompleteWitness\(scope: string, running: Run \| null, first: Run \| null, second: Run \| null, total: number\): boolean \{([\s\S]*?)\n\}/u);
test("a paused abort is active only with stable incomplete same-scope work", () => {
  expect(match).not.toBeNull();
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync("function read(scope: string, running: Run | null, first: Run | null, second: Run | null, total: number): boolean {" + match![1] + "\n}\nreturn read(scope, running, first, second, total);");
  const read = new Function("scope", "running", "first", "second", "total", code);
  const running = { scope: "run.2", status: "Running · Solve", progress: "96 of 256 steps" };
  const held = { scope: "run.2", status: "Paused · Solve", progress: "96 of 256 steps" };
  expect(read("run.2", running, held, held, 256)).toBe(true);
  expect(read("run.2", running, { ...held, status: "Pausiert · Lösen", progress: "96 von 256 Schritten" }, { ...held, status: "Pausiert · Lösen", progress: "96 von 256 Schritten" }, 256)).toBe(true);
  expect(read("run.2", { ...running, status: "Finalized" }, held, held, 256)).toBe(false);
  expect(read("run.2", running, held, { ...held, scope: "run.3" }, 256)).toBe(false);
  expect(read("run.2", running, held, { ...held, progress: "97 of 256 steps" }, 256)).toBe(false);
  expect(read("run.2", running, { ...held, progress: "256 of 256 steps" }, { ...held, progress: "256 of 256 steps" }, 256)).toBe(false);
  expect(read("run.2", running, { ...held, progress: "" }, { ...held, progress: "" }, 256)).toBe(false);
  expect(read("run.2", running, held, held, 384)).toBe(false);
});

test("Graph2D requests a held pause before Abort and checks the authored ledger", () => {
  const start = source.indexOf("const abortScope = await start(variant)");
  const end = source.indexOf(".fill.active-abort-observed", start);
  const path = source.slice(start, end);
  expect(path).toContain('variant.variant === "wfc2d"');
  expect(path.indexOf('control("toolRunPause", abortScope)')).toBeLessThan(path.indexOf('control("toolRunAbort", abortScope!)'));
  expect(path).toContain("pausedIncompleteWitness(abortScope");
  expect(path).toContain("historyLabels(abortedHistory.ledger)");
  expect(path).toContain("dismissedPreviewWitness(abortObserved, retained, value)");
});
