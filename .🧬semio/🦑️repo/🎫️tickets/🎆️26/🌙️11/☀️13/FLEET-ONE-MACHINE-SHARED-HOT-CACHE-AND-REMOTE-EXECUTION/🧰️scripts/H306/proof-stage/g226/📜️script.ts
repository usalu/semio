/** 👁️ Test preload: every test of the process must make at least one assertion (`expect.hasAssertions()` before each test), unless its file is listed exempt in the schema; `SEMIO_TEST_OBSERVED=off` switches the law off for one run.
 * @see ./🟦️.ts */
import assert from "node:assert";
import strictAssert from "node:assert/strict";
import {beforeEach, expect, mock} from "bun:test";
import {installTestObservedLawV1, observeNodeAssertV1} from "./🟦️.ts";

const observe = () => void expect(0).toBe(0);
for (const [name, module] of [["node:assert", assert], ["node:assert/strict", strictAssert]] as const) {
  const wrapped = observeNodeAssertV1(module as never, observe);
  mock.module(name, () => ({default: wrapped, ...wrapped}));
}

installTestObservedLawV1({beforeEach, expect, file: () => Bun.main});
