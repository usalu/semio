import { expect, test } from "bun:test";
import { stageHeldViteInputV1 } from "../🟦️.ts";

test("the release consumes only its admitted Vite output throughout staging", async () => {
  const events: string[] = [];
  const artifact = { path: "/workspace/products/out", recheck: async () => { events.push("check"); } };
  await expect(stageHeldViteInputV1(artifact, "/workspace/other", async () => { events.push("stage"); })).rejects.toThrow("Vite output");
  expect(events).toEqual([]);
  expect(await stageHeldViteInputV1(artifact, artifact.path, async path => { events.push(path); return 42; })).toBe(42);
  expect(events).toEqual(["check", artifact.path, "check"]);
});

test("a changed artifact fails the release", async () => {
  let checks = 0;
  const artifact = { path: "/workspace/products/out", recheck: async () => { if (++checks === 2) throw Error("changed"); } };
  await expect(stageHeldViteInputV1(artifact, artifact.path, async () => 42)).rejects.toThrow("changed");
});
