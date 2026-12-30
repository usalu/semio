import { expect, test } from "bun:test";
import { createHeldCommandsV1, actsOncePerPressV1 } from "./🟦️.ts";

test("held steps gather while in flight and commit after release", async () => {
  const held = createHeldCommandsV1(() => {});
  const owner = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
  const seen: unknown[] = [];
  let done!: () => void;
  const gate = new Promise<void>(resolve => { done = resolve; });
  const send = (step: unknown) => { seen.push(step); return seen.length === 1 ? gate : Promise.resolve(); };
  held.press("ArrowLeft", "left", send, owner);
  held.press("ArrowLeft", "left", send, owner);
  held.press("ArrowLeft", "left", send, owner);
  held.release("Other");
  expect(held.open()).toBe(true);
  held.release("ArrowLeft");
  expect(held.open()).toBe(false);
  done();
  for (let i = 0; i < 10; i++) await Promise.resolve();
  expect(seen).toEqual([{ hold: "step", times: 1 }, { hold: "step", times: 2 }, { hold: "commit" }]);
});

test("cancel and command boundaries close one session exactly once", async () => {
  const held = createHeldCommandsV1(() => {});
  const owner = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
  const seen: string[] = [];
  held.press("A", "a", async step => { seen.push("a:" + step.hold); }, owner);
  held.press("B", "b", async step => { seen.push("b:" + step.hold); }, { ...owner, windowId: "preview" });
  expect(held.cancel()).toBe(true);
  expect(held.commit()).toBe(false);
  for (let i = 0; i < 10; i++) await Promise.resolve();
  expect(seen).toEqual(["a:step", "a:commit", "b:step", "b:cancel"]);
  expect(actsOncePerPressV1("save", [{ id: "save", kind: "mutation" }])).toBe(true);
  expect(actsOncePerPressV1("save", [{ id: "save", kind: "view" }])).toBe(false);
  expect(actsOncePerPressV1("other", [{ id: "save", kind: "mutation" }])).toBe(false);
});
