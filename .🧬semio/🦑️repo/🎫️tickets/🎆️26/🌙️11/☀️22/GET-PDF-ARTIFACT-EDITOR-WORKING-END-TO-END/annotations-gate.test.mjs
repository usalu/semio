import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";
const fixtures = JSON.parse(await readFile(new URL("./annotations-gate.cases.json", import.meta.url)));
const jobFor = locale => ({ name:"annotations-"+locale, script:"sweep-annotations.ts", args:[locale==="en"?"create":"create-de"], env:{ PDF_STATIC_CREATE_ANNOTATIONS:"1" } });
test("annotations creates two isolated localized release jobs", () => {
  assert.deepEqual(plan(["--site","sealed","--run","r28-annotations","--gates","annotations"]).jobs,["en","de"].map(jobFor));
});
for(const fixture of fixtures) test(fixture.name, () => {
  assert.equal(validateJobEvidence(jobFor(fixture.locale),fixture.rows).pass,fixture.expected);
});
