/** ⏳️ Law: a short change shows nothing, a long one shows the sign until the last long one ends. */
import { expect, test } from "bun:test";
import { createBusySignV1 } from "../🟦️.ts";

const later = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

test("only a change that runs long shows the sign, until it ends", async () => {
  const sign = createBusySignV1(20), quick = sign.begin();
  quick();
  const first = sign.begin(), second = sign.begin();
  const before = sign.shown();
  await later(40);
  const during = sign.shown();
  first();
  first();
  const still = sign.shown();
  second();
  expect([before, during, still, sign.shown()]).toEqual([false, true, true, false]);
});
