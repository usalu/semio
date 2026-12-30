import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";

const cases = JSON.parse(await readFile(new URL("./poc-retention-options-fixture.json", import.meta.url)));
test("smoke options preserve existing flags and opt into retention", () => {
  for (const { args, expected } of cases) assert.deepEqual(parseSmokeArgs(args), expected);
  assert.throws(() => parseSmokeArgs(["trial", "--retention", "--retention"]));
  assert.throws(() => parseSmokeArgs(["trial", "--unknown"]));
  assert.throws(() => parseSmokeArgs(["trial", "--retention-diagnostics"]));
  for (const mode of ["--baseline-svg", "--baseline-svg-menu"]) for (const flag of ["--svg", "--drag", "--retention"]) assert.throws(() => parseSmokeArgs(["trial", mode, flag]));
  assert.throws(() => parseSmokeArgs(["trial", "--baseline-svg", "--baseline-svg-menu"]));
});
