import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { registeredToolExecutableV1 } from "../../../../../🧰️tools/🏃️run/🟦️.ts";
import { localCargoJobserverTokensV1 } from "../../🟦️.ts";
import cases from "./📋️cases.json" with { type: "json" };

test("the native jobserver uses the smaller of the admitted and explicit Cargo slot counts", () => {
  const oracle = spawnSync(registeredToolExecutableV1("python"), [join(import.meta.dir, "🐍️oracle.py")], {input: JSON.stringify(cases), encoding: "utf8"});
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row => row.tokens));
  for (const row of cases) {
    expect(localCargoJobserverTokensV1(row.admitted, {CARGO_BUILD_JOBS: row.configured ?? undefined})).toBe(row.tokens);
  }
});
