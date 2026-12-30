import { spawnSync } from "node:child_process";
import { readFile, realpath } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { plan } from "./static-acceptance-plan.mjs";
import { readStaticRelease } from "./static-release-authority.mjs";
import { readJobEvidence } from "./acceptance-evidence.mjs";

/** ✅️ Reconciles the exact planned jobs with their completed browser results. */
export function passed(site, jobs, report, identity, evidence) {
  return report?.site === site && report.interrupted === false &&
    typeof identity?.sha256 === "string" && report.siteIdentity?.sha256 === identity.sha256 &&
    typeof identity.captureSha256 === "string" && report.siteIdentity.captureSha256 === identity.captureSha256 &&
    Array.isArray(report.results) && report.results.length === jobs.length &&
    Array.isArray(evidence) && evidence.length === jobs.length && jobs.every((name, index) => {
      const result = report.results[index], witness = evidence[index];
      return result?.name === name && result.exitCode === 0 && witness?.name === name && witness.pass === true &&
        typeof witness.sha256 === "string" && result.evidenceSha256 === witness.sha256;
    });
}

/** 📋️ Collects one release watcher’s results and confirms the proof belongs to its Cargo capture. */
export async function reconcile(release, siteName, prefix) {
  const parent = fileURLToPath(new URL(".", import.meta.url));
  const result = spawnSync("repo", ["tools", "exec", "--light", "node", "--", join(parent, "wait-static-candidate.cjs"), release, siteName, prefix, "--plan"], { encoding: "utf8" });
  if (result.status !== 0) throw new Error(result.stderr.trim() || "Could not read the acceptance plan");
  const planned = JSON.parse(result.stdout.slice(result.stdout.indexOf("{"), result.stdout.lastIndexOf("}") + 1));
  const generated = join(parent, "🗑️generated");
  const verifiedSite = await readStaticRelease({
    site: planned.sitePath,
    capture: join(generated, release + ".json"),
    proof: join(generated, release + "-coreproof.json"),
    seal: join(generated, release + "-site-seal.json"),
  });
  const site = await realpath(planned.sitePath);
  const groups = await Promise.all(planned.jobs.map(async group => {
    const selection = plan(group.args.slice(group.args.indexOf("--site")));
    const names = selection.jobs.map(job => job.name);
    const report = await readFile(join(generated, selection.run, "results.json"), "utf8").then(JSON.parse).catch(error => {
      if (error.code === "ENOENT") return undefined;
      throw error;
    });
    const evidence = await Promise.all(selection.jobs.map(async job => ({ name: job.name, ...await readJobEvidence(join(generated, selection.run), job) })));
    return { name: group.name, jobs: names, completed: report?.results ?? [], evidence, pass: passed(site, names, report, verifiedSite, evidence) };
  }));
  return { release, site, componentSha256: verifiedSite.component, siteSha256: verifiedSite.sha256, groups, pass: groups.every(group => group.pass) };
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [release, site, prefix, extra] = process.argv.slice(2);
  if (extra || !/^[a-z][a-z0-9-]{0,40}$/u.test(release ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") ||
      !/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "")) {
    throw new Error("Usage: reconcile-pages-acceptance.mjs <capture> <site> <run-prefix>");
  }
  const outcome = await reconcile(release, site, prefix);
  console.log(JSON.stringify(outcome, null, 2));
  process.exitCode = outcome.pass ? 0 : 1;
}
