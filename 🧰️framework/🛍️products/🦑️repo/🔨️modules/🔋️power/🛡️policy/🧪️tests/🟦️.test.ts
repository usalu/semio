import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { decide } from "../🟦️.ts";
import type { Sample } from "../🟦️.ts";

const { base, cases } = JSON.parse(readFileSync(new URL("./🧫️cases.json", import.meta.url), "utf8"));

for (const fixture of cases) {
  test(fixture.name, () => {
    const { now, maxWatts, lastAttempt } = { ...base, ...fixture };
    const { first, last, interval } = { ...base.sampling, ...fixture.sampling };
    const samples: Sample[] = [];
    for (let at = first; at <= last; at += interval) {
      if (!fixture.omit?.includes(at)) samples.push({ at, ...base.observation, ...fixture.replace?.[at] });
    }
    assert.equal(decide(samples, now, maxWatts, lastAttempt), fixture.expected);
  });
}
