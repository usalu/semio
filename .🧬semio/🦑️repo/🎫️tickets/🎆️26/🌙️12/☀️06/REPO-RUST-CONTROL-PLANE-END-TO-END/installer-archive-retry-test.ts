import {expect, test} from "bun:test";
import {installerObservationRetryV1} from "./installer-archive-observe.ts";
import rows from "./installer-archive-retry-vectors.json" with {type:"json"};

test("installer observation retries only bounded transient failures", () => {
  for (const [code, elapsed, allowed] of rows as [string | null, number, boolean][]) {
    expect(installerObservationRetryV1(code ?? undefined, elapsed)).toBe(allowed);
  }
});
