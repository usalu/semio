import { join, resolve } from "node:path";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { admitAcceptanceSite } from "./static-site-seal.mjs";
import { servePagesStatic } from "./serve-pages-static.ts";
import { python } from "./command-python.ts";
import { jobEnvironment } from "./static-acceptance-plan.mjs";

const site = process.env.PDF_SEALED_SITE;
const sealPath = process.env.PDF_SITE_SEAL;
const mode = process.env.PDF_SELECTED_ATTACHMENT_MODE ?? "full";
if (mode !== "small" && mode !== "full") throw Error("Unknown attachment test mode: " + mode);
if (!site || !sealPath) throw Error("PDF_SEALED_SITE and PDF_SITE_SEAL are required");

const seal = JSON.parse(await readFile(resolve(sealPath), "utf8"));
const source = resolve(site);
const original = await admitAcceptanceSite(source, seal);
const run = "selected-attachment-sealed-" + Date.now();
const output = join(import.meta.dir, "🗑️generated", run);
await mkdir(output, { recursive: false });
await writeFile(join(output, "seal-before.json"), JSON.stringify(original.identity, null, 2));
const server = await servePagesStatic(source);
let status = 1;
try {
  const child = Bun.spawn(["repo", "capacity", "run", "--memory=1400", "--", "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "selected-attachment-journey.ts")], {
    env: jobEnvironment({script:"selected-attachment-journey.ts",env:{PDF_SELECTED_ATTACHMENT_MODE:mode}}, process.env, server.url.href, run + "/browser", join(output,"fixtures")),
    stdout: "inherit",
    stderr: "inherit",
  });
  status = await child.exited;
} finally {
  server.stop(true);
  await original.assertUnchanged();
  const after = await admitAcceptanceSite(source, seal);
  await writeFile(join(output, "seal-after.json"), JSON.stringify(after.identity, null, 2));
}
if (status === 0) {
  const oracle = join(import.meta.dir, "selected-attachment-journey-oracle.py");
  const proof = Bun.spawnSync([...python, oracle, "reconcile", join(output, "browser"), mode], {
    stdout: "pipe", stderr: "pipe", timeout: 45_000,
  });
  if (proof.exitCode !== 0) throw Error("The sealed selected attachment evidence could not be reconciled. " + proof.stderr.toString().slice(-1800));
  const evidence = JSON.parse(proof.stdout.toString());
  await writeFile(join(output, "proof.json"), JSON.stringify({ site: original.identity, ...evidence }, null, 2) + "\n");
}
process.exitCode = status;
