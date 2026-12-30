import { strict as assert } from "node:assert";
import { mkdtemp, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const [sitePath, expectedSite, contractPath, guidePath = "🏢️semio-tech/🔣️jack/🧪️tests/reference-cases.json"] = process.argv.slice(2);
assert.ok(sitePath && expectedSite && contractPath, "Pass a site, its exact identity, and an LSP contract directory");
const site = resolve(sitePath);
const contract = resolve(contractPath);
const contractFiles = [
  join(contract, "🔖️protocol", "🔣️.json"),
  join(contract, "🧪️tests", "🔖️protocol", "🔣️.json"),
];
const contractDigests = () => Promise.all(contractFiles.map(async path =>
  new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex")));
const initialContract = await contractDigests();
const guide = resolve(guidePath);
const guideDigest = async () => new Bun.CryptoHasher("sha256").update(await Bun.file(guide).bytes()).digest("hex");
const initialGuide = await guideDigest();
const generated = join(import.meta.dirname, "🗑️generated");
const outputs = await mkdtemp(join(generated, "wasm-gate-"));
const manifest = await Bun.file(join(site, "semio-site.json")).json();
assert.equal(manifest.site, expectedSite);

const run = async (script: string, args: string[] = []) => {
  const command = Bun.spawn(["repo", join(import.meta.dirname, script), ...args], {
    env: { ...process.env, JACK_PREVIEW_WASM_PACKAGE: join(site, "try") },
    stdin: "ignore", stdout: "pipe", stderr: "pipe",
  });
  const [exit, stdout, stderr] = await Promise.all([command.exited, command.stdout.text(), command.stderr.text()]);
  return { exit, stdout, stderr };
};
const verified = await run("stage-pages.ts", [site, "--verify"]);
assert.equal(verified.exit, 0, verified.stderr);
console.log(verified.stdout.trim());

const checks = [
  { name: "typed-results", script: "typed-playground-wire.ts", args: [site] },
  { name: "output-cap", script: "typed-playground-wire.ts", args: [site, "--output-cap"] },
  { name: "board-endpoints", script: "typed-playground-wire.ts", args: [site, "--board"] },
  { name: "wire-contract", script: "wasm-protocol.ts", args: [contract] },
  { name: "incremental-edits", script: "jack-edit-batch-wasm.mjs", args: [join(site, "try")] },
  { name: "read-laws", script: "wasm-read-laws.ts", args: [site, expectedSite, "--extended", "--parameters", "--structured-errors"] },
  { name: "mutation-laws", script: "wasm-mutation-laws.ts", args: [site, expectedSite] },
  { name: "builtins", script: "wasm-builtin-laws.ts", args: [site, expectedSite] },
  { name: "wide-order-by", script: "sort-width-laws.mjs", args: [expectedSite, site] },
  { name: "numeric-ingress", script: "numeric-ingress-wasm.mjs", args: [expectedSite, site] },
  { name: "language-guide", script: "language-guide-wasm-gate.mjs", args: [site, expectedSite, guide] },
];
let failures = 0;
for (const check of checks) {
  const result = await run(check.script, check.args);
  const output = join(outputs, check.name + ".log");
  await writeFile(output, result.stdout + result.stderr);
  if (result.exit !== 0) failures++;
  console.log(`${result.exit === 0 ? "PASS" : "FAIL"} ${check.name} ${output}`);
}
assert.equal((await Bun.file(join(site, "semio-site.json")).json()).site, expectedSite, "Site changed during the gate");
assert.deepEqual(await contractDigests(), initialContract, "LSP contract changed during the gate");
assert.equal(await guideDigest(), initialGuide, "Language-guide fixture changed during the gate");
const repeated = await run("stage-pages.ts", [site, "--verify"]);
assert.equal(repeated.exit, 0, repeated.stderr);
console.log(`${checks.length - failures}/${checks.length} runtime checks passed for ${expectedSite}.`);
console.log(JSON.stringify({ contract, schema: initialContract[0], vectors: initialContract[1] }));
process.exitCode = failures > 0 ? 1 : 0;
