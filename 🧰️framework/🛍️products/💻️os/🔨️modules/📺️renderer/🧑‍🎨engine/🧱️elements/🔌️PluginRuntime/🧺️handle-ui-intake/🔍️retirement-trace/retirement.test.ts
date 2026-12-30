import { afterEach, expect, it, vi } from "vitest";
import { performance as clock } from "node:perf_hooks";
import { markInstanceLifecycleTurnV1, markRetirementV1 } from "./🟦️.ts";
import law from "./retirement.json";

const name = "semio.instance.lifecycle.turn";
afterEach(() => {
  clock.clearMarks(name);
  clock.clearMarks("semio.instance.lifecycle.retired");
  vi.unstubAllGlobals();
});

it.each(law.flags)("tracks only the retiring owner and bounds marks with %s", flag => {
  vi.stubGlobal("performance", clock);
  const { pluginId, instanceId } = law.owner;
  const emit = (step: number) => markInstanceLifecycleTurnV1(pluginId, instanceId, step, "poll");
  vi.stubGlobal("localStorage", { getItem: () => { throw new Error("unavailable"); } });
  expect(() => emit(1)).not.toThrow();
  vi.stubGlobal("localStorage", { getItem: () => null });
  emit(2);
  expect(clock.getEntriesByName(name)).toHaveLength(0);
  vi.stubGlobal("localStorage", { getItem: (key: string) => key === flag ? "1" : null });
  markRetirementV1("semio.instance.lifecycle.retired", pluginId, instanceId);
  for (let step = 0; step < law.limit; step++) emit(step);
  law.phases.forEach((phase, step) => markInstanceLifecycleTurnV1(pluginId, instanceId, step, phase as Parameters<typeof markInstanceLifecycleTurnV1>[3]));
  expect(clock.getEntriesByName(name).map(mark => (mark as { detail?: unknown }).detail)).toEqual(law.phases.map((phase, step) => ({ ...law.owner, step, phase })));
  expect(clock.getEntriesByName("semio.instance.lifecycle.retired")).toHaveLength(1);
});
