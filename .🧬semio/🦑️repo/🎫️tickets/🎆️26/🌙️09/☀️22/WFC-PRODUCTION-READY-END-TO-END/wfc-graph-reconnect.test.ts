import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
const source = readFileSync(new URL("./wfc-browser-scenario.ts", import.meta.url), "utf8");
const match = source.match(/export function graphReloadReady\(expected: string\[\], actual: string\[\], panel: boolean, pane: boolean\): boolean \{([\s\S]*?)\n\}/u);
test("same authored history prefix requires both public panels", () => {
  expect(match).not.toBeNull();
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync("function read(expected: string[], actual: string[], panel: boolean, pane: boolean): boolean {" + match![1] + "\n}\nreturn read(expected,actual,panel,pane);");
  const read = new Function("expected", "actual", "panel", "pane", code);
  expect(read(["Create tile", "Change seed"], ["Create tile", "Change seed", "older"], true, true)).toBe(true);
  expect(read(["Create tile", "Change seed"], [], true, true)).toBe(false);
  expect(read(["Create tile", "Change seed"], ["Change seed", "Create tile"], true, true)).toBe(false);
  expect(read(["Create tile"], ["Create tile"], false, true)).toBe(false);
  expect(read(["Create tile"], ["Create tile"], true, false)).toBe(false);
  expect(read([], [], true, true)).toBe(false);
});
test("graph retry observes load badge and avoids reopening an open panel", () => {
  expect(source).toContain('[data-semio-history-reprojection="load"]');
  expect(source).toContain("if (!panel && Date.now() >= nextOpen");
  expect(source).toContain("graphReloadReady(expected, actual, panel && body, pane)");
  expect(source).toContain('surfaceWitness(target, pinSurface(target), viewportEvidence(target, "before")).catch(');
  expect(source).toContain('surfaceWitness(target, pinSurface(target), viewportEvidence(target, "after")).catch(');
  expect(source).toContain('if (matches && stableScreenshotPath && typeof pixels !== "string") writeFileSync(stableScreenshotPath, pixels);');
});

test("Graph2D gets a bounded stable-baseline retry and records missing evidence", () => {
  expect(source).toContain('variant.variant === "wfc2d" ? await graphPreviewBaseline(variant) : await previewDigest(variant)');
  expect(source).toContain('wfc2d.preview.baseline-diagnostic');
  expect(source).toContain('canvas.width');
});
