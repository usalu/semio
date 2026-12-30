import assert from "node:assert/strict";
import { test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const dev = repo + "/🎛️commands/🛠️dev";
const warden = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden";
const distribution = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";

for (const [label, path] of [
  ["capacity Warden loop", warden + "/🔁️loop/🟦️.ts"],
  ["managed admission", dev + "/🚦️preflight/admission.ts"],
  ["preflight gate", dev + "/🚦️preflight/🚪️gate/🟦️.ts"],
  ["finite build command", dev + "/🌱️birth/🟦️.ts"],
  ["prepared playground", dev + "/🎮️playground/📸️prepared/🟦️.ts"],
  ["playground public entry", repo + "/📦️packages/🟦️typescript/🎮️playground/🟦️.ts"],
  ["browser distribution compiler entry", distribution],
  ["static-site packer", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts"],
]) {
  test("DWG release loads " + label + " before entering the memory queue", async () => {
    const owner = pathToFileURL(resolve(process.cwd(), path)).href;
    await assert.doesNotReject(import(owner));
  });
}

test("the owned TypeScript linker resolves the browser distribution before waiting for a release grant", async () => {
  const owner = pathToFileURL(resolve(process.cwd(), dev + "/🚦️preflight/🟦️.ts")).href;
  const { preflightPortsV1, preflightV1 } = await import(owner);
  const root = process.cwd();
  assert.deepEqual(await preflightPortsV1.link(resolve(root, distribution), "bun"), []);
  const request = { variant: "stdio-dwg-ac1024", renderer: "react", profile: "release" };
  const report = await preflightV1(root, request, preflightPortsV1, () => {}, ["typescript"]);
  assert.deepEqual(report.findings.filter(finding => finding.severity === "refuse"), []);
}, 30_000);
