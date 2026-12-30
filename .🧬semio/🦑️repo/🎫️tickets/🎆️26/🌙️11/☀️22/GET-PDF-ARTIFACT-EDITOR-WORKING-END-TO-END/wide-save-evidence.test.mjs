import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";
const jobs = plan(["--site","sealed","--run","r28-save","--gates","save"]).jobs;
const fixtures = JSON.parse(await readFile(new URL("./wide-save-evidence-cases.json", import.meta.url)));
for (const fixture of fixtures) test(fixture.name, () => {
  const job = jobs.find(job => job.name === fixture.job);
  assert.equal(validateJobEvidence(job, fixture.data).pass, fixture.expected);
});
