/** 📦 Publishes R366 only after its complete pinned release evidence is present. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { basename, dirname, relative, resolve } from "node:path";
import { r366BrowserFiles, r366BrowserFingerprint } from "./ifc-r366-browser-sweep.ts";
import { parseFileEvidence } from "./ifc-file-evidence-parser.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const root = import.meta.dirname, generated = resolve(root, "🗑️generated");
const checkout = "/Users/ueli/Documents/ifc.semio-tech.com";
const pin = "9b6e2640b1c7fe54c64576928e11d4ead07e86f42af3a5303275331736694dfc";
const acceptedPrior = new Set([
  "8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e",
  "4f414232cf0441ecb346126cc2fafc32953209ed828394e4e47a0a6e5f123166",
]);
const candidate = resolve(generated, "r366-candidate-a");
const authenticated = resolve(generated, "r366-owner-auth");
const registry = "ca1c5fc8b22480813df4294b2dbe7bfbf4e71182d6e63d4025e48e9ebabe8c4e";
const sweep = "20261231T180553947Z-46173-9cwf6g";
const priorPublisher = "20261231T183930963Z-7203-w749yp";
const runPath = (run: string, file: string) => resolve(".cache/f/runs", run, file);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const receipt = async (id: string) => {
  const result = JSON.parse(await readFile(runPath(id, "run.json"), "utf8"));
  assert.equal(result.id, id);
  return result;
};
const output = async (id: string) => {
  try { return await readFile(runPath(id, "output.log"), "utf8"); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    return Buffer.from(Bun.gunzipSync(await readFile(runPath(id, "output.log.gz")))).toString("utf8");
  }
};
const check = async (id: string, witness: string) => {
  assert.match(id, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  assert.equal((await receipt(id)).exitCode, 0, id);
  assert.ok((await output(id)).includes(witness), id);
};

const [webkitRun] = Bun.argv.slice(2);
assert.ok(webkitRun);
for (const [run, witness] of [
  ["20261231T180502879Z-27338-8viv2m", '"strict":true'],
  ["20261231T180533206Z-38376-g80k2d", "25 expect() calls"],
  ["20261231T180549886Z-44494-4a7zru", "21 expect() calls"],
  ["20261231T180610864Z-52579-2k6hnq", "44 expect() calls"],
  ["20261231T180615962Z-54732-yjnn0a", '"installed":false'],
  ["20261231T180634379Z-61551-cm7kzg", pin],
  [webkitRun, '"nativeDownload":true'],
] as const) await check(run, witness);
assert.ok((await output(webkitRun)).includes(pin));

interface Entry { file: string; before: string | null; after: string | null; bytes: number }
const expectedPlan = "70ab7667d3c7fb5f00396a28f0292e2eaa979594bd7689bf80b580da5379fb7f";
const planName = "ifc-standalone-r366-plan.json", planPath = resolve(generated, planName);
const original = await readFile(planPath);
assert.equal(hash(original), expectedPlan);
const frozen: { version: number; scope: string; files: Entry[] } = JSON.parse(original.toString());
assert.equal(frozen.files.length, 16);
assert.equal(frozen.files.filter(entry => entry.after === null).length, 2);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, pin);
await readPinnedStandaloneIfcSite(authenticated, pin);
assert.equal(await r366BrowserFingerprint(), registry);

const deadline = performance.now() + 10_800_000;
for (;;) {
  const [results, previous] = await Promise.all([receipt(sweep), receipt(priorPublisher)]);
  if (results.state !== "running") {
    assert.equal(results.state, "finished");
    assert.equal(results.exitCode, 0);
    if (previous.state !== "running") break;
  }
  assert.ok(performance.now() < deadline, "R366 is still awaiting qualification");
  await Bun.sleep(15_000);
}

const log = await output(sweep);
const final = log.trim().split("\n").findLast(line => line.startsWith('{"candidate":'));
assert.ok(final);
assert.deepEqual(JSON.parse(final), { candidate, manifestSha256: pin, caseManifest: registry, outcomes: Array(14).fill(0) });
const slices = log.split(/(?=^bun test v)/mu).filter(text => text.startsWith("bun test v"));
assert.equal(slices.length, 14);
const qualified = { files: 0, cases: 0, assertions: 0 };
for (const [index, result] of slices.entries()) {
  const slice = index + "/14";
  const files = r366BrowserFiles.slice(Math.floor(index * r366BrowserFiles.length / 14), Math.floor((index + 1) * r366BrowserFiles.length / 14));
  const evidenceLine = result.split("\n").find(line => line.startsWith('{"slice":"' + slice + '"'));
  assert.ok(evidenceLine, slice);
  assert.deepEqual(JSON.parse(evidenceLine), {
    slice, candidate, manifestSha256: pin, caseManifest: registry, cases: files.map(file => basename(file)), exit: 0,
  });
  const evidence = parseFileEvidence(result, files.map(file => relative(process.cwd(), file) + ":"));
  assert.equal(evidence.fail, 0);
  qualified.files += files.length;
  qualified.cases += evidence.pass;
  qualified.assertions += evidence.assertions;
}

assert.equal(qualified.files, 404);
assert.equal(await r366BrowserFingerprint(), registry);
const installed = hash(await readFile(resolve(checkout, ".ifc-poc.json")));
assert.ok(acceptedPrior.has(installed));
await readPinnedStandaloneIfcSite(checkout, installed);
await readPinnedStandaloneIfcSite(authenticated, pin);
const invoke = async (args: string[], env = process.env) => {
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", ...args], { stdin: "inherit", stdout: "inherit", stderr: "inherit", env });
  assert.equal(await child.exited, 0, args[0]);
};

assert.equal(hash(await readFile(planPath)), expectedPlan);
await writeFile(resolve(generated, "r366-r359-source-plan.json"), original, { flag: "wx" });
const recipe = "ifc-standalone-r366-portable.ts";
await invoke([resolve(root, recipe), "--plan"]);
const regenerated = await readFile(planPath);
const current: typeof frozen = JSON.parse(regenerated.toString());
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

await invoke([resolve(root, "ifc-earlier-property-install.ts"), planName, hash(regenerated), recipe, "--apply"]);
for (const entry of current.files) {
  const file = resolve(entry.file);
  if (entry.after === null) assert.equal(existsSync(file), false, entry.file);
  else assert.equal(hash(await readFile(file)), entry.after, entry.file);
}
const ordinary = resolve(generated, "r366-ordinary");
await invoke([resolve(dirname(resolve(app.file)), "build.ts"), ordinary]);
assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256, pin);
await invoke([resolve(root, "ifc-poc-stage.ts"), ordinary, checkout, installed, pin]);
await invoke([resolve(root, "ifc-held-label-webkit-run.ts"), checkout, pin, resolve(generated, "ifc-webkit-download-host"),
  resolve(generated, "wk-r366-physical-held-label.json"), resolve(generated, "wk-r366-physical-held-label.ifc")]);
await invoke(["test", resolve(root, "ifc-focused-draft-drop-browser.test.ts")],
  { ...process.env, IFC_POC_TEST_DIR: checkout, IFC_POC_TEST_MANIFEST: pin });
assert.equal((await readPinnedStandaloneIfcSite(checkout, pin)).size, 10);
console.log(JSON.stringify({ physical: checkout, pin, registry, qualified }));
