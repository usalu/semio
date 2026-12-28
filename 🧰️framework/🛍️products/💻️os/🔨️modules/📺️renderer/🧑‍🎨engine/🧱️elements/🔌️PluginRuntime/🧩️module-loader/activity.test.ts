import { expect, it } from "vitest";
import cases from "./activity.cases.json";
import { createPluginActivity, onPluginHandleWorkIdleV1, pluginHandleHasActiveWorkV1 } from "./activity.ts";

it.each(cases)("protects only live editor work during group retirement ($name)", async ({ instances, requests, active }) => {
  const handles = [{}, {}];
  const actors = new Map<number, string>();
  const activity = createPluginActivity(handles[0]!, () => actors.size > 0);
  for (let id = 0; id < instances; id++) actors.set(id, "editor");
  const calls = Array.from({ length: requests }, () => {
    let finish!: () => void;
    const pending = activity(() => new Promise<void>(resolve => { finish = resolve; }));
    return { finish, pending };
  });
  expect(pluginHandleHasActiveWorkV1(handles[0]!)).toBe(active);
  expect(pluginHandleHasActiveWorkV1(handles[1]!)).toBe(false);
  let wakes = 0;
  const cancel = onPluginHandleWorkIdleV1(handles[0]!, () => { wakes += 100; });
  cancel();
  const release = onPluginHandleWorkIdleV1(handles[0]!, () => { wakes++; });
  actors.clear();
  activity.settled();
  for (const call of calls) {
    expect(pluginHandleHasActiveWorkV1(handles[0]!)).toBe(true);
    expect(wakes).toBe(0);
    call.finish();
    await call.pending;
  }
  expect(pluginHandleHasActiveWorkV1(handles[0]!)).toBe(false);
  expect(wakes).toBe(active ? 1 : 0);
  release();
  const failed = activity(async () => { throw new Error("cancelled"); });
  let resumed = false;
  onPluginHandleWorkIdleV1(handles[0]!, () => { resumed = true; });
  await expect(failed).rejects.toThrow("cancelled");
  expect(resumed).toBe(true);
  expect(pluginHandleHasActiveWorkV1(handles[0]!)).toBe(false);
});
