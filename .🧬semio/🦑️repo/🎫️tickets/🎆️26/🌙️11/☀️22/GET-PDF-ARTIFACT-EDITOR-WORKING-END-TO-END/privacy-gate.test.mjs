import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
import { jobEnvironment, plan } from "./static-acceptance-plan.mjs";

const fixtures = JSON.parse(await readFile(new URL("./privacy-gate-cases.json", import.meta.url)));
const job = { name: "privacy", script: "sweep-file-privacy.ts", args: [], env: {} };
for (const fixture of fixtures) test(fixture.name, () => {
  assert.equal(validateJobEvidence(job, fixture.verdict).pass, fixture.expected);
});

test("privacy uses its isolated fixture and strips ambient overrides", () => {
  const planned = plan(["--site","sealed","--run","r28-privacy","--gates","privacy"]).jobs;
  assert.deepEqual(planned, [job]);
  assert.deepEqual(jobEnvironment(job, { PATH:"/bin", PDF_ACCEPTANCE_PYTHON:"/oracle", PDF_MALICIOUS_OVERRIDE:"loud" }, "http://127.0.0.1:99/", "r28-privacy/privacy", "fixture"), {
    PATH:"/bin", PDF_ACCEPTANCE_PYTHON:"/oracle", PDF_PANE_URL:"http://127.0.0.1:99/", PDF_JOURNEY_OUT:"r28-privacy/privacy",
  });
});
