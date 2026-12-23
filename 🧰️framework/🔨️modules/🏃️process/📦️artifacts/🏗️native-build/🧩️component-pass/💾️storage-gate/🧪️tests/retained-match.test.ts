import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { retainedMatchV1, type RetainedAttemptV1, type RetainedChargeV1, type RetainedContextV1, type RetainedObservationV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/retained-match.json" with { type: "json" };

type Case = Readonly<{ name: string; current: RetainedContextV1; attempt: RetainedAttemptV1; charges: readonly RetainedChargeV1[]; observed: Readonly<Record<string, RetainedObservationV1>>; expected: unknown }>;
const cases = fixtures.cases as unknown as readonly Case[];

test("a missing storage credit names the differing context, the agreeing keys and the unchanged files", () => {
  for (const row of cases) expect(retainedMatchV1(row.current, row.attempt, row.charges, (path) => row.observed[path]), row.name).toEqual(row.expected as never);
});

test("the match vectors agree with an independent oracle", () => {
  const result = spawnSync(testPythonV1() ?? "python3", ["-I", "-c", String.raw`import json,sys
def match(c):
    a=c["attempt"]
    keys={x["key"] for x in c["charges"]}
    hit=[u for u in a["units"] if u["key"] in keys]
    same=lambda f:c["observed"].get(f["path"])=={"size":f["size"],"modifiedNs":f["modifiedNs"]}
    return {"differs":[n for n in ("lane","source","toolchain") if a[n]!=c["current"][n]],"recorded":len(a["units"]),"planned":len(c["charges"]),"matched":len(hit),"present":sum(all(map(same,u["files"])) for u in hit)}
print(json.dumps([match(c) for c in json.load(sys.stdin)]))
`], { input: JSON.stringify(cases), encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  expect(JSON.parse(result.stdout)).toEqual(cases.map((row) => row.expected));
});
