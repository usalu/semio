/** 🧹️ Tests of the root hygiene law: the shared vectors, an independent Python computation, and the live repository root.
 * @see ../🟦️.ts */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { requirePinnedTestToolV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import { rootHygieneBreachesV1 } from "../🟦️.ts";
import policy from "../🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const python = requirePinnedTestToolV1("python");
const ORACLE = "import json,re,sys,unicodedata\np=json.load(open(sys.argv[1],encoding='utf-8'));n=lambda s:unicodedata.normalize('NFC',s)\nok={n(x) for x in p['allowed']+p['machineState']};pats=[re.compile(x) for x in p['machineStatePatterns']]\nrows=json.load(sys.stdin)\nprint(json.dumps([sorted((e for e in r if n(e) not in ok and not any(q.fullmatch(n(e)) for q in pats)),key=lambda e:e.encode('utf-16-be')) for r in rows],ensure_ascii=False))";

test("every vector of the root hygiene law is reported exactly", () => {
  for (const row of fixture.cases) expect(rootHygieneBreachesV1(row.entries), row.name).toEqual(row.breaches);
});

test("the independent Python computation reports the same breaches for every vector", () => {
  const result = spawnSync(python, ["-I", "-c", ORACLE, join(dirname(fileURLToPath(import.meta.url)), "..", "🔣️.json")], { input: JSON.stringify(fixture.cases.map((row) => row.entries)), encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  expect(JSON.parse(result.stdout)).toEqual(fixture.cases.map((row) => row.breaches));
});

test("the allowlist names no duplicate and no path", () => {
  const names = [...policy.allowed, ...policy.machineState];
  expect(new Set(names).size).toBe(names.length);
  for (const name of names) expect(name.includes("/") || name.includes("\\"), name).toBe(false);
});

test("the repository root holds no entry outside the allowlist", () => {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../..");
  expect(rootHygieneBreachesV1(readdirSync(root))).toEqual([]);
});
