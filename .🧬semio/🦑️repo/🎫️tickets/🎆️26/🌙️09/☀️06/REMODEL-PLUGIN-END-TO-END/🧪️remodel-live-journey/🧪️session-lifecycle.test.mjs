import { test, expect } from "bun:test";
import { EventEmitter } from "node:events";
import fixture from "./🧫️session-lifecycle.json" with { type: "json" };
import { trackSessionLifecycleV1, closeUnadoptedContextV1 } from "./📜️session-lifecycle.mjs";

test("lifecycle records are bounded, ordered and detached after disconnect or disposal", () => {
  const browser = new EventEmitter(), context = new EventEmitter(), page = new EventEmitter();
  let time = 0;
  const tracker = trackSessionLifecycleV1(browser, context, page, () => time), events = tracker.events;
  time = 100; page.emit("crash"); time = 200; page.emit("close"); time = 300; browser.emit("disconnected"); time = 400; context.emit("close");
  browser.emit("disconnected");
  expect(events).toEqual(fixture.events);
  expect(browser.listenerCount("disconnected")).toBe(0);
  const bounded = trackSessionLifecycleV1(browser, new EventEmitter(), page, () => 0, 2);
  page.emit("crash"); page.emit("close"); page.emit("crash");
  expect(bounded.events.map(row => row.kind)).toEqual(fixture.bounded);
  bounded.dispose();
});

test("only a newly owned unadopted context is closed on failure", async () => {
  const counts = [0, 0, 0];
  await closeUnadoptedContextV1({ close: async () => { counts[0]++; } }, true, false);
  await closeUnadoptedContextV1({ close: async () => { counts[1]++; } }, false, false);
  await closeUnadoptedContextV1({ close: async () => { counts[2]++; } }, true, true);
  expect(counts).toEqual([fixture.ownedCloseCount, fixture.sharedCloseCount, fixture.adoptedCloseCount]);
});
