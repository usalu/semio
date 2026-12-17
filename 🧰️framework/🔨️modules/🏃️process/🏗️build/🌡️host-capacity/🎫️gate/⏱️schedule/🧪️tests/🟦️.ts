/** ⏱️ Verifies the real host scheduler cancellation boundary. */
import { expect, test } from "bun:test";
import { realHostScheduleV1 as schedule } from "../🟦️.ts";
import fixture from "./🔣️.json";

test("a stopped one-shot and periodic timer never invoke their callback", async () => {
  const { delayMilliseconds, waitMilliseconds, invocations } = fixture.cancelled;
  let observed = 0;
  const increment = () => { observed += 1; };
  schedule.after(increment, delayMilliseconds)();
  schedule.every(increment, delayMilliseconds)();
  await schedule.delay(waitMilliseconds, new AbortController().signal);
  expect(observed).toBe(invocations);
});

test("aborting a scheduled wait rejects before the timer fires", async () => {
  const controller = new AbortController();
  const waiting = schedule.delay(fixture.abort.delayMilliseconds, controller.signal);
  controller.abort();
  await expect(waiting).rejects.toMatchObject({ name: fixture.abort.reason });
});
