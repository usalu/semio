import { test, expect } from "bun:test";
import { reservationWatchV1, RETENTION_POLICY_V1 as policy } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🪫️retention/🟨️.mjs";

test("active low usage can discard a grant needed in a later phase", () => {
  let state;
  let keep;
  for (let now = 0; now <= policy.afterMilliseconds; now += 10000) {
    const next = reservationWatchV1(state, { grantedMegabytes: 6515, observedMegabytes: 2297, nowMs: now, shrinks: 0 });
    state = next.state;
    keep = next.keepMegabytes ?? keep;
  }
  expect(keep).toBe(3446);
  const observed = 5500;
  const events: string[] = [];
  const wait = (milliseconds: number) => { events.push("suspend", "wait:" + milliseconds, "resume"); };
  if (observed > keep * 0.9) wait(90000);
  expect(Math.ceil(observed * 1.25)).toBe(6875);
  const bookable = 6553;
  const rejectsAfterTimeout = keep < bookable && observed > keep * 1.15;
  expect(events).toEqual(["suspend", "wait:90000", "resume"]);
  if (rejectsAfterTimeout) events.push("plan-grant", "terminate", "readmit");
  expect(events.slice(3)).toEqual(["plan-grant", "terminate", "readmit"]);
  const phaseFloor = 6200;
  const withFloor = Math.max(keep, phaseFloor);
  expect(observed > withFloor * 0.9).toBe(false);
  expect(withFloor < bookable && observed > withFloor * 1.15).toBe(false);
  expect(6515 - withFloor).toBe(315);
});
