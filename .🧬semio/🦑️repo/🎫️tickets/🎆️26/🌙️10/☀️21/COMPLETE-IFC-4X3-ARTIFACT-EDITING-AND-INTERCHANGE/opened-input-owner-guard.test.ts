import { expect, test } from "bun:test";
import { openedInputOwnerProposalV1 } from "./opened-input-owner-proposal";

test("proposed owner enforces input bounds, exact target and closure", async () => {
  let value = "old", count = 1, blurred = false;
  const locator = {
    first: () => locator, waitFor: async () => {}, count: async () => count,
    fill: async (next: string) => { value = next; },
    inputValue: async () => value,
    blur: async () => { blurred = true; },
  };
  const page = { locator: () => locator, close: async () => {} };
  const owner = openedInputOwnerProposalV1(page as never, new AbortController().signal), ui = owner.ui;
  await ui.fill("#field", "new");
  expect(await ui.inputValue("#field")).toBe("new");
  await ui.blur("#field");
  expect(blurred).toBe(true);
  await expect(ui.fill("#field", "x".repeat(8193))).rejects.toThrow("bound");
  value = "x".repeat(8193);
  await expect(ui.inputValue("#field")).rejects.toThrow("bound");
  count = 2;
  await expect(ui.inputValue(".duplicate")).rejects.toThrow("exactly one");
  await owner.finish();
  expect(() => ui.inputValue("#field")).toThrow("closed");
});

test("cancelled proposed operation closes and drains its owned page", async () => {
  let closed = false, release!: () => void;
  const wait = new Promise<void>(resolve => { release = resolve; });
  const locator = { first: () => locator, waitFor: () => wait, count: async () => 1 };
  const page = { locator: () => locator, close: async () => { closed = true; release(); } };
  const controller = new AbortController(), owner = openedInputOwnerProposalV1(page as never, controller.signal);
  const pending = owner.ui.fill("#missing", "value");
  controller.abort(Error("cancelled"));
  await expect(pending).rejects.toThrow("cancelled");
  expect(closed).toBe(true);
  await owner.finish();
});

test("abort and finish wait for an in-flight underlying operation to settle", async () => {
  let release!: () => void, entered!: () => void, effect = false, settled = false, finished = false;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { release = resolve; });
  const locator = {
    first: () => locator, waitFor: async () => {}, count: async () => 1,
    fill: async () => { entered(); await held; effect = true; },
  };
  const page = { locator: () => locator, close: async () => {} };
  const controller = new AbortController(), owner = openedInputOwnerProposalV1(page as never, controller.signal);
  const pending = owner.ui.fill("#field", "value");
  const observed = pending.then(() => { settled = true; }, () => { settled = true; });
  await started;
  controller.abort(Error("cancelled"));
  const finish = owner.finish().then(() => { finished = true; });
  await Promise.resolve();
  await Promise.resolve();
  expect(settled).toBe(false);
  expect(finished).toBe(false);
  release();
  await expect(pending).rejects.toThrow("cancelled");
  await observed;
  await finish;
  expect(effect).toBe(true);
  expect(finished).toBe(true);
});
