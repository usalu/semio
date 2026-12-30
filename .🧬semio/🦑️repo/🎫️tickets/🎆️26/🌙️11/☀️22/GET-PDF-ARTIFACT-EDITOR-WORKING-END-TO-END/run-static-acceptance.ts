import { lstat, mkdir, realpath } from "node:fs/promises";
import { closeSync, openSync } from "node:fs";
import { join, resolve } from "node:path";
import { jobEnvironment, plan, staticAcceptanceGates } from "./static-acceptance-plan.mjs";
import { readStaticCoreProof } from "./static-core-proof.mjs";
import { admitAcceptanceSite, publishVerifiedReceipt, verifyAcceptanceSite } from "./static-site-seal.mjs";
import { servePagesStatic } from "./serve-pages-static.ts";
import { readJobEvidence } from "./acceptance-evidence.mjs";

const usage = `Usage: repo tools exec --light bun -- run-static-acceptance.ts --site <directory> --run <new-name> [--gates ${staticAcceptanceGates.join(",")}] [--site-seal <file>] [--core-proof <file>] [--memory <MB>] [--merge-history] [--dry-run]`;
if (process.argv.slice(2).includes("--help")) { console.log(usage); process.exit(0); }
const selection = plan(process.argv.slice(2));
const requestedSite = resolve(selection.site);
if (!(await lstat(requestedSite)).isDirectory() || !(await lstat(join(requestedSite, "index.html"))).isFile()) {
  throw Error("Site must be a physical directory containing a regular index.html");
}
const site = await realpath(requestedSite);
const generated = join(import.meta.dir, "🗑️generated");
const output = join(generated, selection.run);
const memoryMb = selection.memory;
const seal = selection.siteSeal ? await Bun.file(resolve(selection.siteSeal)).json() : undefined;
const admittedSite = selection.siteSeal ? await admitAcceptanceSite(site, seal) : undefined;
if (selection.dryRun) {
  console.log(JSON.stringify({ site, siteIdentity: admittedSite?.identity, output, origin: "http://127.0.0.1:<ephemeral>/", memoryMb, jobs: selection.jobs }, null, 2));
  process.exit(0);
}
for (const job of selection.jobs) {
  const proof = job.env.PDF_STATIC_CORE_PROOF;
  if (proof) {
    const record = await Bun.file(resolve(proof)).json();
    readStaticCoreProof(record);
    if (admittedSite && record.captureSha256 !== admittedSite.identity.captureSha256) throw Error("The repeat proof belongs to a different Cargo capture");
  }
}
await mkdir(output);
const server = await servePagesStatic(site);
let active: ReturnType<typeof Bun.spawn> | undefined;
let interrupted = false;
const stop = () => { interrupted = true; active?.kill("SIGTERM"); };
process.on("SIGINT", stop);
process.on("SIGTERM", stop);
const results: { name: string; exitCode: number; evidenceSha256?: string }[] = [];
try {
  await admittedSite?.assertUnchanged();
  for (const job of selection.jobs) {
    if (interrupted) break;
    const env = jobEnvironment(job, process.env, server.url.href, selection.run + "/" + job.name, join(output, "fixtures"));
    const log = join(output, job.name + ".log");
    const fd = openSync(log, "wx");
    console.log("Starting", job.name, "→", log);
    try {
      active = Bun.spawn(["repo", "capacity", "run", `--memory=${memoryMb}`, "--", "repo", "tools", "exec", "--light", job.runtime ?? "bun", "--", join(import.meta.dir, job.script), ...job.args], { env, stdout: fd, stderr: fd });
      let exitCode = await active.exited;
      const evidence = exitCode === 0 ? await readJobEvidence(output, job) : undefined;
      if (evidence && !evidence.pass) {
        console.error("Invalid journey evidence", job.name, evidence.reason);
        exitCode = 1;
      }
      results.push({ name: job.name, exitCode, evidenceSha256: evidence?.sha256 });
      console.log(exitCode === 0 ? "PASS" : "FAIL", job.name, exitCode);
    } finally { active = undefined; closeSync(fd); }
  }
} finally {
  server.stop(true);
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);
  let siteIdentity;
  try {
    if (admittedSite) {
      const currentIdentity = await verifyAcceptanceSite(site, seal);
      await admittedSite.assertUnchanged();
      siteIdentity = currentIdentity;
    }
  } finally {
    await publishVerifiedReceipt(join(output, "results.json"), { site, siteIdentity, interrupted, results });
  }
}
process.exitCode = !interrupted && results.length === selection.jobs.length && results.every(result => result.exitCode === 0) ? 0 : 1;
