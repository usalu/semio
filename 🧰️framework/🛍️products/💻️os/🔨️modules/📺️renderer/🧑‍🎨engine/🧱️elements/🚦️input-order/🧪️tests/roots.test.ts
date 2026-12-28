/** 🚦️ Queued events and the published frame belong to the shell that received the input. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { inputBarrierForRootV1, heldQueueOfV1 } from "../🟦️.ts";
import cases from "./roots.json";
import labels from "./labels.json";
import { busySignTextV1 } from "../../🏛️ShellHost/⏳️busy-sign/🟦️.ts";
import { documentSwitchTextV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.ts";

for (const row of cases) test(`two editors handling ${row.action}`, async () => {
  const page = JSDOM.fragment("<main></main><aside></aside>");
  const root = { current: page.querySelector("main") };
  const sibling = { current: page.querySelector("aside") };
  const primary = inputBarrierForRootV1(root);
  const secondary = inputBarrierForRootV1(sibling);
  const frames: string[] = [];
  primary.publishedBy(async () => { frames.push("primary"); });
  secondary.publishedBy(async () => { frames.push("secondary"); });
  let finish!: () => void;
  const command = new Promise<void>(resolve => { finish = resolve; });
  primary.track(row.action, row.origin, command);
  expect(inputBarrierForRootV1(root)).toBe(primary);
  expect(heldQueueOfV1(primary)).not.toBe(heldQueueOfV1(secondary));
  expect([primary.pending(), primary.busy()]).toEqual([row.pending, row.busy]);
  expect([secondary.pending(), secondary.busy()]).toEqual([false, false]);
  finish();
  await command;
  await Promise.resolve();
  expect(frames).toEqual(row.busy ? ["primary"] : []);
  expect(primary.busy()).toBe(false);
});

for (const row of labels) test(`opening labels follow ${row.locale}`, () => {
  expect(busySignTextV1(row.locale)).toBe(row.sign);
  expect(documentSwitchTextV1(row.locale, "cancel")).toBe(row.cancel);
  const title = "$&.draw";
  const opening = documentSwitchTextV1(row.locale, "opening", title);
  expect(opening).toContain(title);
  expect(opening).not.toContain("{name}");
});

test("replacing a viewport leaves only the current frame publisher attached", async () => {
  const barrier = inputBarrierForRootV1({});
  const calls: string[] = [];
  const first = barrier.publishedBy(async () => { calls.push("old"); });
  const second = barrier.publishedBy(async () => { calls.push("current"); });
  first();
  await barrier.until(Promise.resolve());
  second();
  await barrier.until(Promise.resolve());
  expect(calls).toEqual(["current"]);
});
