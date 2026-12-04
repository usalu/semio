import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { relative } from "node:path";

const [variant, stage, origin, run = "history"] = process.argv.slice(2);
assert.match(variant, /^fem[23]d$/u);
assert.match(stage, /^[a-z0-9-]+$/u);
assert.match(run, /^[a-z0-9-]+$/u);
assert.equal(new URL(origin).hostname, "127.0.0.1");
const evidenceRoot = new URL("./🗑️generated/", import.meta.url);
const identity = await Bun.file(new URL(stage + "/local-build.json", evidenceRoot)).json();
const coreRoute = "/🔌️plugin-modules/🏗️fem/semio_hub_fem_component.core.wasm";
async function observe() {
  const response = await fetch(new URL(coreRoute, origin), { signal: AbortSignal.timeout(120000) });
  assert.equal(response.status, 200);
  assert.ok(response.body);
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of response.body) { hash.update(chunk); bytes += chunk.byteLength; }
  const sha256 = hash.digest("hex");
  assert.equal(sha256, identity.coreSha256);
  return { sha256, bytes };
}
const before = await observe();
const scenario = relative(process.cwd(), fileURLToPath(new URL("./" + variant + "-history-finalize-scenario.mjs", import.meta.url)));
const output = fileURLToPath(new URL(variant + "-" + stage + "-" + run + "/", evidenceRoot));
const evidence = new URL(variant + "-" + stage + "-" + run + ".json", evidenceRoot);
const trial = { variant, origin, buildSha256: identity.wasmSha256, before };
await Bun.write(evidence, JSON.stringify({ phase: "running", ...trial }, null, 2));
console.log(JSON.stringify(trial));
const args = ["./📜️script.ts", "dev", "time-travel", "--scenario", scenario, "--renderer", "react", "--serve", origin, "--locales", "en", "--only", variant === "fem2d" ? "24,9" : "24", "--out", output];
const child = Bun.spawn(["repo", ...args], { stdout: "inherit", stderr: "inherit", env: { ...process.env, SEMIO_BUILD_MODE: "prototype" } });
const exitCode = await child.exited;
const after = await observe();
assert.deepEqual(after, before);
const result = { phase: "complete", ...trial, after, exitCode };
await Bun.write(evidence, JSON.stringify(result, null, 2));
console.log(JSON.stringify(result));
process.exitCode = exitCode;
