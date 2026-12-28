import { expect, test } from "bun:test";
import { createHeldCommandsV1, createShellKeyboardV1, type HeldStepV1 } from "../../⏸️held-command/🟦️.ts";
import cases from "./owners.json";
import documents from "./documents.json";
import isEqual from "lodash/isEqual";
import { inputBarrierForRootV1 } from "../../../🚦️input-order/🟦️.ts";

function keyboardFor(shell: object) {
  return createShellKeyboardV1(inputBarrierForRootV1(shell));
}

for (const row of cases) test(row.name, () => {
  const events: string[] = [];
  const group = createHeldCommandsV1(() => {});
  const record = (owner: string) => async (step: HeldStepV1) => {
    events.push([owner, step.hold, ...(step.hold === "step" ? [step.times] : [])].join(":"));
  };
  const origin = { shell: {}, pluginId: "drawing", appId: "edit", instanceId: 1, windowId: "a" };
  group.press("KeyA", "move", record("first"), origin);
  group.press("KeyA", "move", record("first"), origin);
  group.press("KeyA", "move", record("second"), { ...origin, ...row.target });
  group.release("KeyA");
  expect(events).toEqual(row.steps);
});

for (const row of documents) test(`checkpoint isolation for ${row.name}`, async () => {
  const owner = { shell: {}, pluginId: "drawing", appId: "edit", instanceId: 1, windowId: "canvas" };
  const left = keyboardFor(owner.shell);
  const right = keyboardFor({});
  const steps: string[] = [];
  const expected = isEqual([row.pluginId, row.instanceId], [owner.pluginId, owner.instanceId]);
  expect(expected).toBe(row.commit);
  left.held.press("ArrowRight", "nudge", async step => { steps.push(step.hold); }, owner);
  expect(right.held.commitFor(owner.pluginId, owner.instanceId)).toBe(false);
  expect(left.held.commitFor(row.pluginId, row.instanceId)).toBe(expected);
  expect(left.held.open()).toBe(!expected);
  left.held.release("ArrowRight");
  await left.enqueue(async () => {});
  expect(steps).toEqual(["step", "commit"]);
});

test("releasing a key queues the final step and commit before the next command in this shell only", async () => {
  const owner = { shell: {}, pluginId: "drawing", appId: "edit", instanceId: 1, windowId: "canvas" };
  const first = keyboardFor(owner.shell);
  const other = keyboardFor({});
  const events: string[] = [];
  let resume!: () => void;
  const wait = new Promise<void>(resolve => { resume = resolve; });
  const run = async (step: HeldStepV1) => {
    events.push(step.hold === "step" ? `step:${step.times}` : step.hold);
    if (events.length === 1) await wait;
  };
  for (let i = 0; i < 3; i++) first.held.press("ArrowRight", "nudge", run, owner);
  first.held.release("ArrowRight");
  const next = first.enqueue(async () => { events.push("next"); });
  await other.enqueue(async () => { events.push("other"); });
  expect(events).toEqual(["step:1", "other"]);
  resume();
  await next;
  expect(events).toEqual(["step:1", "other", "step:2", "commit", "next"]);
});

test("a document load waits for its own released press but leaves other documents free", async () => {
  const owner = { shell: {}, pluginId: "drawing", appId: "edit", instanceId: 1, windowId: "canvas" };
  const keyboard = keyboardFor(owner.shell);
  let resume!: () => void;
  const wait = new Promise<void>(resolve => { resume = resolve; });
  const sequence: string[] = [];
  keyboard.held.press("ArrowRight", "nudge", async step => {
    sequence.push(step.hold);
    if (step.hold === "step") await wait;
  }, owner);
  keyboard.held.release("ArrowRight");
  const load = keyboard.held.finishFor("drawing", 1).then(() => sequence.push("load"));
  await keyboard.held.finishFor("drawing", 2);
  expect(sequence).toEqual(["step"]);
  resume();
  await load;
  expect(sequence).toEqual(["step", "commit", "load"]);
  expect(keyboard.held.commitFor("drawing", 1)).toBe(false);
});
