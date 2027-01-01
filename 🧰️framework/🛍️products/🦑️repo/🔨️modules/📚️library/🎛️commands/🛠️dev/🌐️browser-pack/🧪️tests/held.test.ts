import { expect, test } from "bun:test";
import { runNativeBrowserPackV1, stageHeldViteInputV1 } from "../🟦️.ts";

test("IFC direct release pack refuses without native component custody", async () => {
  const args = ["stdio-ifc-4x3", "source", "candidate"];
  const before = process.env.SEMIO_RELEASE_KIND;
  process.env.SEMIO_RELEASE_KIND = "release";
  try {
    await expect(runNativeBrowserPackV1(process.cwd(), { capabilities: { arguments: ["repo", "dev", "browser-pack", ...args] } } as never, args)).rejects.toThrow("IFC direct release requires native component custody");
  } finally {
    if (before === undefined) delete process.env.SEMIO_RELEASE_KIND;
    else process.env.SEMIO_RELEASE_KIND = before;
  }
});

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
