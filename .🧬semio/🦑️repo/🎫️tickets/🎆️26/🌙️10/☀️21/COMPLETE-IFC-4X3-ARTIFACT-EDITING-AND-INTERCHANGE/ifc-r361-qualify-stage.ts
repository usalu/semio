/** 📦 Qualifies the R361 inventory and installs the guarded ordinary build. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename, dirname, relative, resolve } from "node:path";
import { browserSuiteFiles, browserSuiteFingerprint } from "./ifc-browser-suite-evidence.ts";
import { parseFileEvidence } from "./ifc-file-evidence-parser.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const root = import.meta.dirname, output = resolve(root, "🗑️generated");
const candidate = resolve(output, "r361-a"), authenticated = resolve(output, "r361-auth");
const checkout = "/Users/ueli/Documents/ifc.semio-tech.com";
const pin = "4f414232cf0441ecb346126cc2fafc32953209ed828394e4e47a0a6e5f123166";
const installed = "8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const run = "20261231T170726053Z-68695-vcbqwy";
const geckoRun = "20261231T170637801Z-27803-daof10";
const runPath = (id: string, file: string) => resolve(".cache/f/runs", id, file);
const status = async (id: string) => JSON.parse(await readFile(runPath(id, "run.json"), "utf8"));
const readOutput = async (id: string) => {
  try { return await readFile(runPath(id, "output.log"), "utf8"); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    return Buffer.from(Bun.gunzipSync(await readFile(runPath(id, "output.log.gz")))).toString("utf8");
  }
};
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const planFile = "ifc-standalone-r361-plan.json";
const plan = await readFile(resolve(output, planFile));
assert.equal(hash(plan), "a1b912f391535b7f885acba62c42ba5809b39599ad6faecb0072a924d0708800");
const { files: entries } = JSON.parse(plan.toString());
assert.equal(entries.length, 1);
const [entry] = entries;
const source = resolve(entry.file);
const requireSource = async (expected: string) => assert.equal(hash(await readFile(source)), expected, source);
await requireSource(entry.before);
assert.equal(browserSuiteFiles.length, 403);
const fingerprint = await browserSuiteFingerprint();
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, pin);
await readPinnedStandaloneIfcSite(authenticated, pin);
await readPinnedStandaloneIfcSite(checkout, installed);
const gecko = await status(geckoRun);
assert.equal(gecko.exitCode, 0);
const geckoLog = await readOutput(geckoRun);
assert.ok(geckoLog.includes('"manifest":"' + pin + '"') && geckoLog.includes('"isolationGuidance":true') && geckoLog.includes('"hiddenGuidance":true') && geckoLog.includes('"exactUndoRedo":true'));
const deadline = performance.now() + 7200000;
for (;;) {
  const receipt = await status(run);
  assert.equal(receipt.id, run);
  if (receipt.state !== "running") {
    assert.equal(receipt.state, "finished");
    assert.equal(receipt.exitCode, 0);
    break;
  }
  assert.ok(performance.now() < deadline, "Release sweep is still waiting or executing");
  await Bun.sleep(10000);
}
const log = await readOutput(run);
const handoff = log.split("\n").findLast(line => line.startsWith('{"candidate":') && line.includes('"outcomes":'));
assert.ok(handoff);
const prior = JSON.parse(handoff);
assert.equal(prior.candidate, candidate);
assert.equal(prior.manifestSha256, pin);
assert.equal(prior.caseManifest, fingerprint);
assert.deepEqual(prior.outcomes, Array(14).fill(0));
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
  assert.equal(receipt.caseManifest, fingerprint);
  assert.deepEqual(receipt.cases, files.map(file => basename(file)));
  const evidence = parseFileEvidence(text, files.map(file => relative(process.cwd(), file) + ":"));
  assert.equal(evidence.fail, 0);
  qualified.files += files.length;
  qualified.cases += evidence.pass;
  qualified.assertions += evidence.assertions;
}
assert.equal(qualified.files, 403);
assert.equal(await browserSuiteFingerprint(), fingerprint);
await requireSource(entry.before);
await readPinnedStandaloneIfcSite(checkout, installed);
const invoke = async (args: string[], env = process.env) => {
  const child = Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{ stdin: "inherit", stdout: "inherit", stderr: "inherit", env });
  assert.equal(await child.exited, 0, args[0]);
};
const ordinary = resolve(output, "r361-ordinary");
await invoke([resolve(root, "ifc-earlier-property-install.ts"), planFile, hash(plan), "ifc-standalone-r361-portable.ts", "--apply"]);
await requireSource(entry.after);
await invoke([resolve(dirname(source), "build.ts"), ordinary]);
assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256, pin);
await invoke([resolve(root, "ifc-poc-stage.ts"), ordinary, checkout, installed, pin]);
await invoke([resolve(root, "ifc4-inch-keyboard-webkit-run.ts"), checkout, pin, resolve(output, "ifc-webkit-download-host"),
  resolve(output, "wk-r361-physical-inch-proof.json"), resolve(output, "wk-r361-physical-inch-native.ifc")]);
await invoke([resolve(root, "ifc-firefox-r359-explicit-port.ts"), "--r359-large-column", "--r360-guidance", "--r361-hidden-guidance"],
  { ...process.env, MOZ_DISABLE_UPDATE_PROCESSING: "1", IFC_POC_TEST_DIR: checkout, IFC_EXPECTED_MANIFEST_SHA256: pin });
assert.equal((await readPinnedStandaloneIfcSite(checkout, pin)).size, 10);
console.log(JSON.stringify({ physical: checkout, pin, fingerprint, qualified }));
