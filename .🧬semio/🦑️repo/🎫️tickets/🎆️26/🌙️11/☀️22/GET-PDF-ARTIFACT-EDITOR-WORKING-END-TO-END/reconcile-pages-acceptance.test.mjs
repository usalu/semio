import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { passed } from "./reconcile-pages-acceptance.mjs";

const exact = { sha256: "a".repeat(64), captureSha256: "b".repeat(64) };
const identities = {
  "site-mismatch": { ...exact, sha256: "c".repeat(64) },
  "capture-mismatch": { ...exact, captureSha256: "c".repeat(64) },
  swapped: { sha256: exact.captureSha256, captureSha256: exact.sha256 },
};

for (const fixture of JSON.parse(readFileSync(new URL("./reconcile-pages-acceptance-cases.json", import.meta.url), "utf8"))) {
  test(fixture.name, () => {
    const currentHash = "d".repeat(64);
    const evidence = fixture.jobs.map(name => ({ name: fixture.evidence === "wrong-job" ? "other" : name,
      pass: fixture.evidence !== "failed", sha256: fixture.evidence === "changed" ? "e".repeat(64) : currentHash }));
    const report = fixture.missing ? undefined : {
      site: fixture.site ?? "exact",
      interrupted: fixture.interrupted ?? false,
      siteIdentity: fixture.identity === "missing" ? undefined : identities[fixture.identity] ?? exact,
      results: fixture.reported.map(([name, exitCode]) => ({ name, exitCode, evidenceSha256: fixture.evidence === "unbound" ? undefined : currentHash })),
    };
    assert.equal(passed("exact", fixture.jobs, report, exact, evidence), fixture.pass);
  });
}
