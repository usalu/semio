import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { plan } from "./static-acceptance-plan.mjs";

test("the sealed plan includes split startup and all supplemental feature journeys", () => {
  const cases = JSON.parse(readFileSync(new URL("./sealed-pages-groups.json", import.meta.url), "utf8"));
  const watcher = fileURLToPath(new URL("./wait-static-candidate.cjs", import.meta.url));
  const result = spawnSync(process.execPath, [watcher,"rel29","out26","r29","--plan"], { encoding:"utf8" });
  assert.equal(result.status, 0, result.stderr);
  const groups = JSON.parse(result.stdout).jobs;
  const observed = Object.fromEntries(groups.filter(group => Object.hasOwn(cases, group.name)).map(group => {
    const requested = plan(group.args.slice(group.args.indexOf("--site")));
    assert.match(requested.siteSeal, /rel29-site-seal\.json$/u);
    return [group.name, requested.jobs.map(job => job.name)];
  }));
  assert.deepEqual(observed, cases);
  const names = groups.flatMap(group => plan(group.args.slice(group.args.indexOf("--site"))).jobs.map(job => job.name));
  assert.equal(new Set(names).size, names.length);
});
