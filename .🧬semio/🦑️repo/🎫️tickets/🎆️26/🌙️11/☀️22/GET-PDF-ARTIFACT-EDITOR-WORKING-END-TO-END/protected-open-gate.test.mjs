import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { validateJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";
const fixtures = JSON.parse(await readFile(new URL("./protected-open-gate.cases.json", import.meta.url)));
test("static protected open binds separate locales to the fixture suite", () => {
  const { jobs } = plan(["--site","sealed","--run","r28-protected","--gates","protected-open"]);
  assert.deepEqual(jobs, ["en","de"].map(locale => ({
    name:"protected-open-"+locale, script:"protected-open.ts", args:[], env:{ PDF_PROTECTED_STATIC_LOCALE:locale },
  })));
});
for (const fixture of fixtures) test(fixture.name, () => {
  const locale = fixture.locale;
  const job = { name:"protected-open-"+locale, script:"protected-open.ts", args:[], env:{ PDF_PROTECTED_STATIC_LOCALE:locale } };
  assert.equal(validateJobEvidence(job, fixture.verdict).pass, fixture.expected);
});
