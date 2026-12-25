/** ♻️ Laws of the window descriptor cache: a window is built again exactly when one of its own inputs says something else. */
import { createElement } from "react";
import deepEqual from "fast-deep-equal";
import { expect, it } from "vitest";
import { createWindowDescriptorCacheV1, sameWindowInputV1 } from "../../♻️descriptor-cache/🟦️.ts";

const run = () => {
  const cache = createWindowDescriptorCacheV1<{ id: string }>(), built: string[] = [];
  const app = { id: "bim" }, dispatch = () => {};
  const refresh = (tool: Record<string, string>, engagement: Record<string, unknown>) => ["plan", "world", "section", "schedule"].map((id) => cache.take(id, [app, dispatch, tool[id], structuredClone(engagement[id])], () => { built.push(id); return { id }; }));
  return { cache, built, refresh };
};

it("builds one window per tool key and per refresh of that window, never the others", () => {
  const { built, refresh } = run();
  const status = (step: string) => ({ plan: { status: [{ id: "step", content: step }] }, world: { status: [] }, section: { status: [] }, schedule: {} });
  const first = refresh({ plan: "select" }, status("Select"));
  expect(built).toEqual(["plan", "world", "section", "schedule"]);
  built.length = 0;
  refresh({ plan: "wall" }, status("Select"));
  const armed = refresh({ plan: "wall" }, status("Click the start point"));
  expect(built, "the armed tool, then its step").toEqual(["plan", "plan"]);
  expect(armed.map((window, index) => window === first[index])).toEqual([false, true, true, true]);
  refresh({ plan: "wall" }, status("Click the start point"));
  expect(built.length, "a refresh that says the same builds nothing").toBe(2);
});

it("forgets a closed window", () => {
  const { cache, built, refresh } = run();
  refresh({}, {});
  cache.keep(new Set(["plan"]));
  built.length = 0;
  refresh({}, {});
  expect(built).toEqual(["world", "section", "schedule"]);
});

it("compares plain data by content, as an independent comparison does, and everything else by identity", () => {
  const data = [{ a: 1, b: [1, { c: null }] }, { a: 1, b: [1, { c: 2 }] }, { a: 1 }, { a: 1, b: undefined }, [], [1], [undefined], {}, "x", 0, null, undefined];
  for (const left of data) for (const right of data) expect(sameWindowInputV1(left, structuredClone(right)), JSON.stringify([left, right])).toBe(deepEqual(left, right));
  const element = () => createElement("b", null, "x");
  for (const make of [element, () => () => {}, () => new Map([[1, 2]]), () => new (class Store { root = 1; })()]) {
    const one = make();
    expect(sameWindowInputV1(one, one)).toBe(true);
    expect(sameWindowInputV1(one, make())).toBe(false);
  }
});
