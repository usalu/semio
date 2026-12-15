import { expect, test } from "bun:test";
import { authoredCanvasSurface, canvasWitnessSetting, setCanvasWitness, traceCommitSource } from "./wfc-commit-trace.ts";

const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/", import.meta.url);

test("the opt-in probe instruments both real owners without touching package mirrors", async () => {
  for (const suffix of ["🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts", "🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts", "📐️Canvas2dHost/🟦️.tsx"]) {
    const url = new URL(suffix, root);
    const source = await Bun.file(url).text();
    const instrumented = traceCommitSource(source, decodeURIComponent(url.pathname));
    expect(instrumented).not.toBe(source);
    expect(traceCommitSource(source, decodeURIComponent(url.pathname), false) === source).toBe(!suffix.endsWith(".tsx"));
    expect(instrumented).toContain(suffix.endsWith(".tsx") ? "data-wfc-trace-layers" : "[wfc-commit-trace-error]");
    expect(() => new Bun.Transpiler({ loader: suffix.endsWith(".tsx") ? "tsx" : "ts" }).transformSync(instrumented)).not.toThrow();
    expect(traceCommitSource("mirror", `/💻️os/📦️packages/🔨️modules/${suffix}`)).toBe("mirror");
  }
});

test("strict authored canvas variants enable the quiet witness with an explicit opt-out", () => {
  for (const variant of ["bitmap", "grid2d"]) {
    expect(canvasWitnessSetting(variant, false, undefined)).toBe("1");
    expect(canvasWitnessSetting(variant, false, "0")).toBe("0");
    expect(canvasWitnessSetting(variant, true, undefined)).toBeUndefined();
  }
  expect(canvasWitnessSetting("wfc3d", false, undefined)).toBeUndefined();
});

test("the authored canvas witness leaves exact output pin pixels mandatory", () => {
  expect(authoredCanvasSurface("wfc.bitmap.input")).toBe(true);
  expect(authoredCanvasSurface("wfc.grid2d.surface.grid")).toBe(true);
  expect(authoredCanvasSurface("wfc.bitmap.output")).toBe(false);
  expect(authoredCanvasSurface("wfc.grid2d.surface.preview")).toBe(false);
});

test("generated defaults do not leak across variants and explicit settings are restored", () => {
  for (const configured of [undefined, "0", "1"]) {
    const env: Record<string, string | undefined> = {};
    setCanvasWitness(env, configured);
    setCanvasWitness(env, canvasWitnessSetting("grid2d", false, configured));
    expect(env.WFC_CANVAS_WITNESS).toBe(configured ?? "1");
    setCanvasWitness(env, configured);
    expect(env.WFC_CANVAS_WITNESS).toBe(configured);
    setCanvasWitness(env, canvasWitnessSetting("wfc3d", false, configured));
    expect(env.WFC_CANVAS_WITNESS).toBe(configured);
  }
});
