/** 🛂 Checks that staging shares the exact complete receipt-bound release gate. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { validate } from "jsonschema";
import fixture from "./readiness-gate-cases.json";
import { expectedLanes, runReadinessLanes, verifyReadinessMatrix } from "./readiness-plan.ts";

const complete = () => ({
  receiptSha256: fixture.receipt,
  complete: true,
  receiptVerified: true,
  passed: true,
  results: fixture.lanes.map(name => ({ name, exitCode: 0, signal: null as string | null })),
});

test("the neutral gate requires every browser, command, validation, accessibility, and speed verdict", () => {
  expect(validate(fixture, { type: "object", required: ["receipt", "lanes", "refusals"], properties: {
    receipt: { type: "string", pattern: "^[a-f0-9]{64}$" },
    lanes: { type: "array", minItems: 37, uniqueItems: true, items: { type: "string" } },
    refusals: { type: "array", minItems: 14 },
  } }).valid).toBe(true);
  expect(expectedLanes).toEqual(fixture.lanes);
  expect(() => verifyReadinessMatrix(complete(), fixture.receipt)).not.toThrow();
});

for (const refusal of fixture.refusals) {
  test(`staging refuses ${refusal.kind} ${refusal.lane ?? "candidate receipt"}`, () => {
    const matrix = complete();
    const index = matrix.results.findIndex(result => result.name === refusal.lane);
    if (refusal.kind === "receipt") matrix.receiptSha256 = refusal.value!;
    if (refusal.kind === "missing") matrix.results.splice(index, 1);
    if (refusal.kind === "failed") matrix.results[index].exitCode = 1;
    if (refusal.kind === "signal") matrix.results[index].signal = "SIGTERM";
    if (refusal.kind === "duplicate") matrix.results[index] = matrix.results[index - 1];
    expect(() => verifyReadinessMatrix(matrix, fixture.receipt)).toThrow();
  });
}

test("candidate verification isolates shared transfer counters and performance from concurrent journeys", async () => {
  const cases = fixture.schedule;
  const db = new Database(":memory:");
  db.run("CREATE TABLE activity (step INTEGER PRIMARY KEY, job TEXT NOT NULL, change INTEGER NOT NULL)");
  const event = db.prepare("INSERT INTO activity(job, change) VALUES (?, ?)");
  const resolve = new Map<string, () => void>();
  const updates: string[][] = [];
  const run = runReadinessLanes(cases.jobs.map(name => ({ name })), cases.limit, async ({ name }) => {
    event.run(name, 1);
    await new Promise<void>(finish => resolve.set(name, finish));
    event.run(name, -1);
    return name;
  }, results => updates.push([...results]));
  const nextTick = () => new Promise<void>(done => setImmediate(done));
  for (const name of cases.finishes) {
    await nextTick();
    expect(resolve.has(name), name).toBe(true);
    resolve.get(name)!();
  }
  expect(await run).toEqual(cases.jobs);
  const witness = db.query(`WITH trace AS (
    SELECT job, change, SUM(change) OVER (ORDER BY step) AS running FROM activity
  ) SELECT MAX(running) AS peak, MAX(CASE WHEN job = 'performance' AND change = 1 THEN running END) AS performance, MAX(CASE WHEN job LIKE 'site-lifecycle-%' AND change = 1 THEN running END) AS lifecycle FROM trace`).get();
  db.close();
  expect(witness).toEqual({ peak: cases.expectedPeak, performance: cases.exclusive, lifecycle: cases.exclusive });
  expect(updates).toEqual([
    ["site-lifecycle-en"],
    ["site-lifecycle-en", "site-lifecycle-de"],
    ["site-lifecycle-en", "site-lifecycle-de", "clipboard"],
    ["site-lifecycle-en", "site-lifecycle-de", "clipboard", "touch"],
    cases.jobs.slice(0, -1),
    cases.jobs,
  ]);
});
