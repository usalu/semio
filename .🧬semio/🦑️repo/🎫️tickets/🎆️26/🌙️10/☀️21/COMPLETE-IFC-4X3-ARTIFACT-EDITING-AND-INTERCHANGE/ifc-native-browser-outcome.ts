/** 🎯 Requires the exact IFC journeys to pass on their first Chromium attempt. */
import assert from "node:assert/strict";

type Attempt = { status: string; retry: number };
type Test = { expectedStatus: string; projectName: string; status: string; results: Attempt[] };
type Spec = { title: string; ok: boolean; tests: Test[] };
type Suite = { specs?: Spec[]; suites?: Suite[] };
type Report = { errors: unknown[]; suites: Suite[] };

function collectSpecs(suite: Suite): Spec[] {
  return [...(suite.specs ?? []), ...(suite.suites ?? []).flatMap(collectSpecs)];
}

export function requireIfcBrowserOutcome(value: unknown, titles: readonly string[]): number {
  const report = value as Report;
  assert.ok(Array.isArray(report.errors) && report.errors.length === 0, "IFC Playwright reported a runner error");
  assert.ok(Array.isArray(report.suites), "No IFC Playwright suites were reported");
  const specs = report.suites.flatMap(collectSpecs);
  assert.deepEqual(specs.map(spec => spec.title).sort(), [...titles].sort(), "The required IFC browser journeys did not all run");
  for (const spec of specs) {
    assert.equal(spec.ok, true, spec.title);
    assert.equal(spec.tests.length, 1, spec.title);
    const [test] = spec.tests;
    assert.equal(test.projectName, "chromium", spec.title);
    assert.equal(test.expectedStatus, "passed", spec.title);
    assert.equal(test.status, "expected", spec.title);
    assert.equal(test.results.length, 1, spec.title);
    assert.equal(test.results[0].status, "passed", spec.title);
    assert.equal(test.results[0].retry, 0, spec.title);
  }
  return specs.length;
}

/** 🔍 Matches the exact journey title at the end of Playwright's qualified title. */
export function ifcBrowserJourneyPatternV1(titles: readonly string[]): string {
  assert.ok(titles.length > 0 && titles.every(title => title.length > 0) && new Set(titles).size === titles.length, "The IFC Playwright journey plan is ambiguous");
  const escaped = titles.map(title => title.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return "(?:" + escaped.join("|") + ")$";
}
