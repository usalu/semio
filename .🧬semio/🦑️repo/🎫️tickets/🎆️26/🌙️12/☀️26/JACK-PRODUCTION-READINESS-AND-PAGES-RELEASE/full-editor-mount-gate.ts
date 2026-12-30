import assert from "node:assert/strict";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { editorDraftRecoverySteps, verifyEditorScenarios } from "./editor-scenario-report.ts";

const [sitePath, expectedSite, ...options] = process.argv.slice(2);
const handoff = /^--receipt=([a-z0-9]{1,3})$/u.exec(options[0] ?? "")?.[1];
assert.ok(sitePath && /^[a-f0-9]{16}$/u.test(expectedSite ?? "")
  && (options.length === 0 || (options.length === 1 && handoff)),
  "Pass the assembled Pages root, its 16-character site ID, and optionally --receipt=<short name>");
const site = resolve(sitePath);
const manifestFile = Bun.file(join(site, "semio-site.json"));
const manifest = await manifestFile.json();
assert.equal(manifest.site, expectedSite, "The site's manifest identity differs from the requested release");
const generated = join(import.meta.dirname, "🗑️generated");
const out = await mkdtemp(join(generated, "mounted-jack-"));
const controlledEnvironment = {
  ...process.env,
  PLAYWRIGHT_BROWSERS_PATH: process.env.PLAYWRIGHT_BROWSERS_PATH ??
    resolve(".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright"),
};
const cancelEnvironment = { ...controlledEnvironment };
for (const name of ["JACK_CANCEL_TRACE", "JACK_GUEST_TRACE", "JACK_HOST_TRACE", "JACK_TURN_PROFILE",
  "JACK_PAGE_TRACE", "JACK_CANCEL_DEFER_FOLLOWUP", "JACK_CANCEL_SKIP"]) delete cancelEnvironment[name];
Object.assign(cancelEnvironment, { JACK_EDITOR_SITE_ROOT: site, JACK_CANCEL_MAX_MS: "1000", JACK_CANCEL_REPETITIONS: "2" });

const checks: { name: string; args: string[]; env?: typeof controlledEnvironment }[] = [
  { name: "completion-undo-redo", args: [join(import.meta.dirname, "editor-assist-history.ts"), site, expectedSite] },
  { name: "typed-cancel", args: ["tools", "exec", "--light", "node", "--",
    join(import.meta.dirname, "editor-typed-cancel-probe.mjs")], env: cancelEnvironment },
  ...["chromium", "firefox", "webkit"].map(browser => ({
    name: `mounted-${browser}`,
    args: [join(import.meta.dirname, "preview-browser.ts"), site, "/try/", "--pages", `--browser=${browser}`,
      "--editor-assists", "--editor-origin-unavailable", "--shared-history", "--reference", "--reference-count", "--axe"],
  })),
];
const scenarioOwner = resolve(import.meta.dirname,
  "../../..", "🌙️11", "☀️20", "RUN-JACK-END-TO-END-ON-ARTIFACTS", "jack-site-acceptance.mjs");
const scenarioSets = [
  { name: "editor-scenarios", gpu: false, steps: [
    "boot.first-visit", "boot.offline-second-visit", "shipped.welcome-read", "shipped.welcome-path",
    "type.run-at-once", "type.run-at-once-button", "type.run-at-once-text-kept",
    ...editorDraftRecoverySteps,
    "write.preview-apply", "write.undo-redo", "write.delete-needs-approval", "help.parameters",
    "help.cancel-long-query", "run.enabled-after-cancel", "ui.keyboard", "ui.names-axe",
    "ui.german", "ui.mobile-390", "ui.tablet-820", "net.clean", "gpu.off",
  ] },
  { name: "editor-gpu-scenarios", gpu: true, steps: [
    "gpu.on", "help.completion-announced", "help.signature", "help.hover", "help.run-selection-keyboard",
  ] },
];
async function run(args: string[], env = controlledEnvironment) {
  const command = Bun.spawn(["repo", ...args], { env, stdout: "pipe", stderr: "pipe" });
  const [exit, stdout, stderr] = await Promise.all([command.exited, command.stdout.text(), command.stderr.text()]);
  return { exit, stdout, stderr };
}
async function verify() {
  const proof = await run([join(import.meta.dirname, "stage-pages.ts"), site, "--verify"]);
  assert.equal(proof.exit, 0, proof.stderr);
  assert.match(proof.stdout, new RegExp(`Proved site ${expectedSite}:`, "u"));
  assert.equal((await manifestFile.json()).site, expectedSite);
}
await verify();
const results = [];
for (const { name, args, env } of checks) {
  const result = await run(args, env);
  const log = join(out, `${name}.log`);
  await writeFile(log, result.stdout + result.stderr);
  results.push({ name, exit: result.exit, log });
  console.log(`${result.exit === 0 ? "PASS" : "FAIL"} ${name} ${log}`);
}
for (const { name, gpu, steps } of scenarioSets) {
  const directory = join(out, name);
  await mkdir(directory);
  const result = await run(["tools", "exec", "--light", "node", "--", scenarioOwner, site, directory,
    "--only", steps.join(","), "--exact", ...(gpu ? ["--gpu"] : [])]);
  const log = join(directory, "run.log");
  let exit = result.exit;
  let diagnostic = "";
  try {
    verifyEditorScenarios(await Bun.file(join(directory, "report.json")).json(), site, gpu, steps);
  } catch (error) {
    exit = exit || 1;
    diagnostic = String(error);
  }
  await writeFile(log, [result.stdout, result.stderr, diagnostic].join("\n"));
  results.push({ name, exit, log });
  console.log(`${exit === 0 ? "PASS" : "FAIL"} ${name} ${log}`);
}
await verify();
const receipt = JSON.stringify({
  site: expectedSite, siteRoot: site, bytes: manifest.bytes, files: manifest.files.length, cancelMilliseconds: 1000, results,
}, null, 2) + "\n";
await writeFile(join(out, "receipt.json"), receipt);
const passed = results.every(result => result.exit === 0);
if (handoff && passed) await writeFile(join(generated, `${handoff}-mount-proof.json`), receipt, { flag: "wx" });
process.exitCode = passed ? 0 : 1;
