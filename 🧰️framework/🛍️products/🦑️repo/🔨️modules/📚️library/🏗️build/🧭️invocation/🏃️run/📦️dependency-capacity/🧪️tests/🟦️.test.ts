import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { releaseDependencyAdvisoryV1 } from "../🟦️.ts";
import { releaseDependencyAdvisoryRequestV1 as selected } from "../../🟦️.ts";
import { invocationPlanRequestV1 } from "../../../🛰️plan/🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

test("the pre-graph callback selects exactly the resolved runnable release", () => {
  const entry = new URL("../../🟦️.ts", import.meta.url);
  const source = readFileSync(entry, "utf8");
  const advisory = source.indexOf("await releaseDependencyAdvisoryV1(");
  const guard = source.indexOf("if(releaseDependencyAdvisoryRequestV1(request))");
  expect(guard).toBeGreaterThan(-1);
  expect(advisory).toBeGreaterThan(guard);
  expect(advisory).toBeLessThan(source.indexOf("await requestInvocationPlanV1({root,request"));
  using oracle = new Database(":memory:");
  const decision = oracle.query(`
    SELECT ?2 IN ('nx','semio') AND ?3 IS 'release'
      AND json_extract(?1,'$[0]')='run'
      AND json_extract(?1,'$[1]') IN ('repo-mcp:install','repo-mcp:install:release')
      AND NOT EXISTS (
        SELECT 1 FROM json_each(?1) WHERE key < COALESCE(
          (SELECT key FROM json_each(?1) WHERE value='--'), json_array_length(?1)
        ) AND (value='--dry-run' OR value LIKE '--graph=%')
      ) AS selected
  `);
  for (const row of cases.selection) {
    expect(decision.get(JSON.stringify(row.args), row.tool, row.mode)).toEqual({ selected: +row.selected });
    expect(selected({ arguments: row.args, tool: row.tool, buildMode: row.mode ?? undefined, targets: [] }), row.args.join(" ")).toBe(row.selected);
  }
});

test.each(cases.planning)("local planning projection $args", async row => {
  const request = await invocationPlanRequestV1(process.cwd(), row.args, row.handoff ? { SEMIO_BUILD_PLAN_REPLY: "{}" } : {});
  expect(request?.tool ?? null).toBe(row.tool);
  expect(request?.buildMode ?? null).toBe(row.mode);
  expect(request !== undefined && selected(request)).toBe(row.selected);
});

test.each(cases.observations)("$source, age $age, used $used, cap $cap", async row => {
  using oracle = new Database(":memory:");
  expect(oracle.query(`
    SELECT CASE WHEN ?1 IN ('cancelled','before') THEN 'cancelled'
      WHEN ?1='owned' AND ?2 BETWEEN 0 AND 10000 AND typeof(?3)='integer' AND ?3>?4 AND ?4>0 THEN 'advisory'
      ELSE 'silent' END AS result
  `).get(row.source, row.age, row.used, row.cap)).toEqual({ result: row.result });

  const controller = new AbortController();
  if (row.source === "before") controller.abort();
  let reads = 0;
  const now = 50000, result = await releaseDependencyAdvisoryV1(process.cwd(), ["run","repo-mcp:install"], { SEMIO_LANGUAGE: row.language }, controller.signal, {
    now: () => now,
    sample: async (_root, signal) => {
      reads++;
      expect(signal).toBe(controller.signal);
      if (row.source === "busy") throw Error("bounded shared lease timed out");
      if (row.source === "cancelled") controller.abort();
      return row.source === "missing" ? undefined : { bytes: row.used, maximumPhysicalBytes: row.cap, atMs: now - row.age };
    },
  }).then(line => ({ line }), error => ({ error }));
  expect(reads).toBe(row.source === "before" ? 0 : 1);
  if (row.result === "advisory") {
    expect("line" in result && result.line).toContain(row.language === "de" ? "Abhängigkeitsspeicher" : "Dependencies store measured");
    expect("line" in result && result.line).toContain(String(row.used));
    expect("line" in result && result.line).toContain(String(row.cap));
  } else if (row.result === "cancelled") {
    expect("error" in result && result.error).toBe(controller.signal.reason);
  } else expect(result).toEqual({ line: undefined });
});
