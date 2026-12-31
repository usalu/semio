/** 📦 Qualifies and publishes the integrated release after the prior Pages operation ends. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { basename, dirname, relative, resolve } from "node:path";
import { browserSuiteFiles, browserSuiteFingerprint } from "./ifc-browser-suite-evidence.ts";
import { parseFileEvidence } from "./ifc-file-evidence-parser.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const root = import.meta.dirname, generated = resolve(root, "🗑️generated");
const checkout = "/Users/ueli/Documents/ifc.semio-tech.com";
const pin = "47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96";
const priorPins = new Set([
  "8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e",
  "4f414232cf0441ecb346126cc2fafc32953209ed828394e4e47a0a6e5f123166",
]);
const candidate = resolve(generated, "r364-a"), authenticated = resolve(generated, "r364-auth");
const registry = "7cccaa6e0c9917ede9030a30daefbf7c857a516142d0a7a76b0d298cc3ee4e0f";
const sweep = "20261231T174311880Z-12554-0s8zlk";
const priorPublisher = "20261231T170758486Z-95514-yo7quy";
const path = (run: string, file: string) => resolve(".cache/f/runs", run, file);
const status = async (run: string) => {
  const receipt = JSON.parse(await readFile(path(run, "run.json"), "utf8"));
  assert.equal(receipt.id, run);
  return receipt;
};
const output = async (run: string) => {
  try { return await readFile(path(run, "output.log"), "utf8"); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    return Buffer.from(Bun.gunzipSync(await readFile(path(run, "output.log.gz")))).toString("utf8");
  }
};
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
interface Entry { file: string; before: string | null; after: string; bytes: number }
const expectedPlan = "95e2979ab38cdd7b381864c8db3e38a69e75a57b9cbfd373b0532a8f6b11a131";
const planName = "ifc-standalone-r364-plan.json";
const planPath = resolve(generated, planName);
const original = await readFile(planPath);
assert.equal(hash(original), expectedPlan);
const frozen: { version: number; scope: string; files: Entry[] } = JSON.parse(original.toString());
assert.equal(frozen.files.length, 7);
assert.equal(await browserSuiteFingerprint(), registry);
assert.equal(browserSuiteFiles.length, 403);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, pin);
await readPinnedStandaloneIfcSite(authenticated, pin);
for (const [run, witness] of [
  ["20261231T173513014Z-65060-22fgdj", "82 expect() calls"],
  ["20261231T173945411Z-17799-zlk7e2", "85 expect() calls"],
  ["20261231T173701376Z-65523-9otw16", "a23913661ae55dbaf8292964196314be18a8173204c43f9dc79c8ad17e02ea9a"],
  ["20261231T173743428Z-4961-2or3fm", '"nativeDownload":true'],
  ["20261231T173820561Z-39362-i8sjly", '"geometryExact":true'],
  ["20261231T173915825Z-89276-v7ycpf", '"newRestoredOffline":true'],
] as const) {
  assert.equal((await status(run)).exitCode, 0);
  assert.ok((await output(run)).includes(witness), run);
}

const deadline = performance.now() + 10_800_000;
for (;;) {
  const [suite, previous] = await Promise.all([status(sweep), status(priorPublisher)]);
  if (suite.state !== "running") {
    assert.equal(suite.state, "finished");
    assert.equal(suite.exitCode, 0);
    if (previous.state !== "running") break;
  }
  assert.ok(performance.now() < deadline, "Release qualification is still waiting or executing");
  await Bun.sleep(10000);
}
const log = await output(sweep);
const final = log.split("\n").findLast(line => line.startsWith('{"candidate":') && line.includes('"outcomes":'));
assert.ok(final);
const handoff = JSON.parse(final);
assert.equal(handoff.candidate, candidate);
assert.equal(handoff.manifestSha256, pin);
assert.equal(handoff.caseManifest, registry);
assert.deepEqual(handoff.outcomes, Array(14).fill(0));
const slices = log.split(/(?=^bun test v)/mu).filter(text => text.startsWith("bun test v"));
assert.equal(slices.length, 14);
const qualified = { files: 0, cases: 0, assertions: 0 };
for (const [index, text] of slices.entries()) {
  const slice = index + "/14";
  const files = browserSuiteFiles.slice(Math.floor(index * browserSuiteFiles.length / 14), Math.floor((index + 1) * browserSuiteFiles.length / 14));
  const result = text.split("\n").find(line => line.startsWith('{"slice":"' + slice + '"'));
  assert.ok(result, slice);
  const receipt = JSON.parse(result);
  assert.equal(receipt.candidate, candidate);
  assert.equal(receipt.manifestSha256, pin);
  assert.equal(receipt.caseManifest, registry);
  assert.deepEqual(receipt.cases, files.map(file => basename(file)));
  const evidence = parseFileEvidence(text, files.map(file => relative(process.cwd(), file) + ":"));
  assert.equal(evidence.fail, 0);
  qualified.files += files.length;
  qualified.cases += evidence.pass;
  qualified.assertions += evidence.assertions;
}

assert.equal(qualified.files, 403);
assert.equal(await browserSuiteFingerprint(), registry);
const installed = hash(await readFile(resolve(checkout, ".ifc-poc.json")));
assert.ok(priorPins.has(installed));
await readPinnedStandaloneIfcSite(checkout, installed);
await readPinnedStandaloneIfcSite(authenticated, pin);
const invoke = async (...args: string[]) => {
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...args], { stdin: "inherit", stdout: "inherit", stderr: "inherit" });
  assert.equal(await child.exited, 0, args[0]);
};
assert.equal(hash(await readFile(planPath)), expectedPlan);
await writeFile(resolve(generated, "r364-r359-source-plan.json"), original, { flag: "wx" });
const recipe = "ifc-standalone-r364-portable.ts";
await invoke(resolve(root, recipe), "--plan");
const publication = await readFile(planPath);
const current: typeof frozen = JSON.parse(publication.toString());
assert.equal(current.version, frozen.version);
assert.equal(current.scope, frozen.scope);
const priorPlan = JSON.parse(await readFile(resolve(generated, "ifc-standalone-r361-plan.json"), "utf8"));
assert.equal(priorPlan.files.length, 1);
const [app] = priorPlan.files;
assert.ok(frozen.files.some(entry => entry.file === app.file));
assert.ok(
  JSON.stringify(current.files) === JSON.stringify(frozen.files) ||
  JSON.stringify(current.files) === JSON.stringify(frozen.files.map(entry => entry.file === app.file ? { ...entry, before: app.after } : entry)),
);
await invoke(resolve(root, "ifc-earlier-property-install.ts"), planName, hash(publication), recipe, "--apply");
for (const entry of current.files) assert.equal(hash(await readFile(resolve(entry.file))), entry.after, entry.file);

const ordinary = resolve(generated, "r364-ordinary");
await invoke(resolve(dirname(resolve(app.file)), "build.ts"), ordinary);
assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256, pin);
await invoke(resolve(root, "ifc-poc-stage.ts"), ordinary, checkout, installed, pin);
await invoke(resolve(root, "ifc-held-label-webkit-run.ts"), checkout, pin, resolve(generated, "ifc-webkit-download-host"),
  resolve(generated, "wk-r364-physical-held-label.json"), resolve(generated, "wk-r364-physical-held-label.ifc"));
assert.equal((await readPinnedStandaloneIfcSite(checkout, pin)).size, 10);
console.log(JSON.stringify({ physical: checkout, pin, registry, qualified }));
