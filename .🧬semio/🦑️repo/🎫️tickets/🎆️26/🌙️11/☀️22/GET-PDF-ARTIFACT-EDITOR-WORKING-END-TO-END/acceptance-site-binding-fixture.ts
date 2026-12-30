import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { snapshotSite } from "./static-site-seal.mjs";
import { passed } from "./reconcile-pages-acceptance.mjs";
import { readJobEvidence } from "./acceptance-evidence.mjs";
import { plan } from "./static-acceptance-plan.mjs";

const generated = join(import.meta.dir, "🗑️generated");
const root = await mkdtemp(join(generated, "rcpt-"));
const site = join(root, "fixture");
const sealPath = join(root, "seal.json");
const index = join(site, "index.html");
const sameBytes = "<!doctype html><title>Sealed test</title>";
const capture = "1".repeat(64);
const prefix = "bind-" + randomBytes(3).toString("hex");
const savedSpawn = Bun.spawn, savedArgv = process.argv, savedExit = process.exitCode ?? 0;
const outcomes = [];
try {
  await mkdir(site);
  await writeFile(index, sameBytes);
  const seal = { ...await snapshotSite(site, capture), site: "fixture" };
  await writeFile(sealPath, JSON.stringify(seal));
  for (const mode of ["pass", "changed", "missing"]) {
    const run = prefix + "-" + mode;
    const args = ["--site", site, "--site-seal", sealPath, "--run", run, "--gates", "large"];
    const browser = plan(args).jobs;
    const output = join(generated, run);
    const jobs = browser.map(item => item.name);
    await writeFile(index, sameBytes);
    process.argv = [savedArgv[0], "run-static-acceptance.ts", ...args];
    process.exitCode = 0;
    Bun.spawn = (_argv, options) => ({
      exited: (async () => {
        const [group, jobName] = options.env.PDF_JOURNEY_OUT.split("/");
        assert.equal(group, run);
        const response = await fetch(options.env.PDF_PANE_URL);
        const changed = mode === "changed" && jobName !== "large-1200k";
        assert.equal(response.status, changed ? 409 : 200);
        if (!changed) assert.match(await response.text(), /Sealed test/u);
        if (mode !== "missing") {
          await mkdir(join(output, jobName));
          const evidence = JSON.stringify([{ step: jobName, pass: true }]);
          await writeFile(join(output, jobName, "journey.json"), evidence);
        }
        if (mode === "changed" && !changed) await writeFile(index, "<!doctype html><title>During test</title>");
        return 0;
      })(),
      kill() {},
    });
    try {
      const loaded = import("./run-static-acceptance.ts?" + mode);
      if (mode === "changed") await assert.rejects(loaded, /inventory changed/u);
      else {
        await loaded;
        assert.equal(process.exitCode, mode === "pass" ? 0 : 1);
      }
      const report = JSON.parse(await readFile(join(output, "results.json"), "utf8"));
      const evidence = await Promise.all(browser.map(async job => ({ name: job.name, ...await readJobEvidence(output, job) })));
      assert.equal(passed(site, jobs, report, seal, evidence), mode === "pass");
      if (mode === "changed") assert.equal(report.siteIdentity, undefined);
      if (mode === "missing") assert.ok(report.results.every(row => row.exitCode !== 0));
      if (mode === "pass") {
        for (const [step, result] of report.results.entries()) {
          const content = await readFile(join(output, result.name, "journey.json"));
          assert.equal(createHash("sha256").update(content).digest("hex"), result.evidenceSha256);
          assert.equal(evidence[step].sha256, result.evidenceSha256);
        }
      }
      outcomes.push(mode);
    } finally {
      Bun.spawn = savedSpawn;
      await rm(output, { recursive: true, force: true });
    }
  }
} finally {
  Bun.spawn = savedSpawn;
  process.argv = savedArgv;
  process.exitCode = savedExit;
  await rm(root, { recursive: true, force: true });
}
assert.deepEqual(outcomes, ["pass", "changed", "missing"]);
console.log("Real Bun acceptance runner passed exact, in-run drift and missing-evidence controls");
