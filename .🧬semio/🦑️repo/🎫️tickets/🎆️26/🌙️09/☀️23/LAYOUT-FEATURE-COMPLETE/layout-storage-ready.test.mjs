import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import { advanceStorageWindow } from "./layout-storage-ready.mjs";

const findLastIndex = createRequire(import.meta.url)("lodash/findLastIndex");
const fixture = JSON.parse(readFileSync(new URL("./layout-storage-ready.vectors.json", import.meta.url), "utf8"));

for (const vector of fixture.cases) {
  test(vector.name, () => {
    const { requiredBytes, stableMs, maximumGapMs } = fixture;
    let window;
    let readyAt = null;
    const observed = vector.samples.map(([at, freeBytes, device]) => ({ at, freeBytes, device }));
    for (const sample of observed) {
      window = advanceStorageWindow(window, sample, requiredBytes, stableMs, maximumGapMs);
      if (window?.ready && readyAt === null) readyAt = sample.at;
    }

    const oracle = observed.find(({ at, freeBytes }, index) => {
      if (freeBytes < requiredBytes) return false;
      const prefix = observed.slice(0, index + 1);
      const invalid = findLastIndex(prefix, (sample, i) => sample.freeBytes < requiredBytes);
      const broken = findLastIndex(prefix, (sample, i) => i > 0 && (
        sample.at - prefix[i - 1].at > maximumGapMs || sample.device !== prefix[i - 1].device
      ));
      return at - prefix[Math.max(invalid + 1, broken, 0)].at >= stableMs;
    });
    assert.equal(readyAt, oracle?.at ?? null);
    assert.equal(readyAt, vector.readyAt);
  });
}
