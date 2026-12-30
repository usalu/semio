import assert from "node:assert/strict";
import { test } from "node:test";
import { difference } from "lodash-es";
import fixture from "./pages-release-profiles-dec28.json" with { type: "json" };
import { runReleaseBrowserChecks } from "./pages-smoke.mjs";

for (const scenario of fixture.scenarios) {
  test(scenario.name, async () => {
    const controller = new AbortController();
    const cancelled = new Error("cancelled");
    const seen = [], phases = [];
    const profile = scenario.checks ?? fixture.profiles;
    const checks = profile.map(([id, label]) => [id, label, async () => {
      seen.push(id);
      if (id === scenario.abort) controller.abort(cancelled);
      if (scenario.failures.includes(id)) throw new Error(id + " refused");
      return { id };
    }]);
    const run = runReleaseBrowserChecks(checks, { signal: controller.signal, progress: label => phases.push(label) });
    if (scenario.abort) await assert.rejects(run, error => error === cancelled);
    else if (scenario.failures.length) await assert.rejects(run, error => {
      assert.ok(error instanceof AggregateError);
      assert.deepEqual(error.errors.map(failed => failed.cause.message), scenario.failures.map(id => id + " refused"));
      return true;
    });
    else assert.deepEqual(Object.keys(await run), difference(scenario.expected, scenario.failures));
    assert.deepEqual(seen, scenario.expected);
    assert.deepEqual(phases, profile.filter(([id]) => scenario.expected.includes(id)).map(([, label]) => label));
  });
}
