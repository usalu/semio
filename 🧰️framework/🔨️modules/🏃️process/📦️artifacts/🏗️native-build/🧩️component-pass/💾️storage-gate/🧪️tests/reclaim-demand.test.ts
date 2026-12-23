/** 🧪️ A finished pass gives up its outputs when the next writer, a remaining pass or a stage, would not keep the reserve free. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";

import { reclaimDemandV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/reclaim-demand.json" with { type: "json" };

for (const row of fixtures.cases) test(row.name, () => { expect(reclaimDemandV1(row)).toBe(row.reclaims); });

test("the vectors agree with an independent model", () => {
  const model = spawnSync(testPythonV1() ?? "python3", ["-I", "-c", String.raw`import json,sys
print(json.dumps([any(c["headroomBytes"]-w<c["reserveBytes"] for w in (c["remainingBytes"],c["stageBytes"])) for c in json.load(sys.stdin)]))`], { input: JSON.stringify(fixtures.cases), encoding: "utf8" });
  expect(model.status, model.stderr).toBe(0);
  expect(JSON.parse(model.stdout)).toEqual(fixtures.cases.map((row) => row.reclaims));
});
