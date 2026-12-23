/** 🐘️ The long-session corpus against an independent queue model and `Buffer`'s own JSON byte length. */
import { expect, test } from "bun:test";
import corpus from "./🧫️fixtures/🐘️long-session/🔣️.json" with { type: "json" };

test("retiring sixteen owners a change holds the queue at the pressure mark, sixteen steps a change do not", () => {
  const { changes, ownersPerChange, stepsPerOwner, pressureMark } = corpus.displaced;
  const most = (owners: number, steps: number): number => {
    let queued: number[] = [];
    let highest = 0;
    for (let change = 0; change < changes; change++) {
      queued = queued.concat(Array(ownersPerChange).fill(stepsPerOwner));
      for (let step = 0, retired = 0; step < steps && retired < owners && queued.length >= pressureMark; step++) {
        if (queued[0] === 0) {
          queued = queued.slice(1);
          retired++;
        } else queued[0]--;
      }
      highest = Math.max(highest, queued.length);
    }
    return highest;
  };
  expect(most(16, 4096)).toBeLessThanOrEqual(pressureMark + ownersPerChange);
  expect(most(Number.POSITIVE_INFINITY, 16)).toBeGreaterThan(1024);
});

test("the large command's text is above the identity ceiling", () => {
  const { forwards, bytesPerForward, ceilingBytes } = corpus.identity;
  const text = JSON.stringify(Array.from({ length: forwards }, (_, index) => String.fromCharCode(97 + (index % 26)).repeat(bytesPerForward)));
  expect(Buffer.byteLength(text)).toBeGreaterThan(ceilingBytes);
});
