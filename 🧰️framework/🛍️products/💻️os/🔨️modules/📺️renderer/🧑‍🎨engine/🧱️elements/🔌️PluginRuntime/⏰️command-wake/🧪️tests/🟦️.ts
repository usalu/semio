/** ⏰️ Law: the host never sleeps on a turn that would bring the guest on, and never spins on a guest that cannot go on. */
import { expect, test } from "bun:test";
import { commandContinuationPauseMsV1 } from "../🟦️.ts";

const ask = (status: string, owed: boolean, quietMs = 0) => commandContinuationPauseMsV1({ status, owed, quietMs, burstMs: 15_000, pauseMs: 25, backoffMaxMs: 250 });

test("work reported or an acknowledgement owed goes on at once", () => {
  expect([ask("more-work", false), ask("more-work", true), ask("idle", true)]).toEqual([0, 0, 0]);
});

test("a guest that cannot go on and is owed nothing is left alone, never asked in a loop", () => {
  expect(ask("idle", false)).toBe(25);
  expect(ask("idle", false, 60_000)).toBe(25);
});

test("work that shows nothing for longer than the burst backs off and stays bounded", () => {
  expect([ask("more-work", false, 15_000), ask("more-work", false, 20_000), ask("more-work", false, 25_000), ask("more-work", false, 90_000)]).toEqual([25, 50, 100, 250]);
});
