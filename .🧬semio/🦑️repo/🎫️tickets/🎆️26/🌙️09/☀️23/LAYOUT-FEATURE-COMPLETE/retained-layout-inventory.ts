/** 🔏️ Holds the accepted Vite payload through private Pages packing. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArtifactInventoryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { scriptInvocationEnvironment, type ScriptInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withViteArtifactInventoryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";

const digest = /^[a-f0-9]{64}$/u;
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const owner = "os-dev:layout:react";
const ticket = dirname(fileURLToPath(import.meta.url));
const site = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const contribution = "✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json";
const managedGuest = ".cache/b/p/m/browser/release/modules/📏️layout";

export async function packRetainedLayoutInventoryV1(
  workspace: string, invocation: ScriptInvocation, environment: NodeJS.ProcessEnv,
  hostRun: string, hostCut: string, nativeRun: string, guestCut: string, tag: string,
): Promise<void> {
  assert.ok(runId.test(hostRun) && runId.test(nativeRun) && digest.test(hostCut) && digest.test(guestCut) &&
    /^c-[a-z0-9-]{1,14}$/u.test(tag), "Expected an exact release pair and private candidate tag");
  const ledger = join(workspace, ".cache/f/runs", hostRun);
  const run = JSON.parse(await readFile(join(ledger, "run.json"), "utf8"));
  const output = (await readFile(join(ledger, "output.log"), "utf8")).split("\n");
  assert.ok(run.id === hostRun && run.state === "finished" && run.exitCode === 0 &&
    run.command.includes("stage-layout-catalog.ts build-layout") &&
    output.includes('[script] {"owner":"workspace-root","command":"build-layout-react-release","stage":"complete"}'),
    "Expected the successful retained Layout host");
  const records = output
    .filter(line => line.startsWith('{"retainedHostInventory":')).map(line => JSON.parse(line));
  assert.equal(records.length, 1, "The retained host must attest exactly one payload");
  const [record] = records;
  assert.ok(record.sourceCut === hostCut && /^vite-[a-f0-9]{12}\.json$/u.test(record.retainedHostInventory) &&
    digest.test(record.sha256), "Invalid retained host inventory attestation");
  const path = join(ticket, "🗑️generated", record.retainedHostInventory);
  const info = await lstat(path);
  assert.ok(info.isFile() && info.nlink === 1 && info.size <= 8_388_608, "Expected a bounded host inventory");
  const bytes = await readFile(path, { signal: invocation.control.signal });
  assert.equal(sha(bytes), record.sha256);
  const proof = JSON.parse(bytes.toString("utf8"));
  const guestReceipt = await readFile(join(workspace, managedGuest, "🧾️receipt.json"));
  assert.ok(proof.version === 1 && proof.sourceCut === hostCut && digest.test(proof.session), "Expected the exact held host source and session");
  if (proof.native !== null) assert.deepEqual(proof.native, { nativeRun, guestCut, guestReceipt: sha(guestReceipt) });
  const nativeLedger = join(workspace, ".cache/f/runs", nativeRun);
  const native = JSON.parse(await readFile(join(nativeLedger, "run.json"), "utf8"));
  assert.ok(native.id === nativeRun && native.state === "finished" && native.exitCode === 0 &&
    native.command.includes("stage-layout-catalog.ts publish-layout-release-component"), "Expected the successful native Layout release");
  const nativeOutput = (await readFile(join(nativeLedger, "output.log"), "utf8")).split("\n");
  const roots = new Set(nativeOutput.flatMap(line => {
    const match = /^\[snapshot\] source root (.+) digest ([a-f0-9]{64})$/u.exec(line);
    return match?.[2] === guestCut ? [match[1]] : [];
  }));
  assert.equal(roots.size, 1, "The native release must attest the exact retained source");
  const [guestRoot] = roots;
  const inventory = parseArtifactInventoryV1(proof.inventory);
  assert.equal(inventory.owner, owner);
  assert.equal(inventory.files.find(file => file.name === "🔌️plugin-modules/📏️layout/🧾️receipt.json")?.sha256, sha(guestReceipt));
  const destination = join(ticket, "🗑️generated", tag);
  const admission = scriptCompilerAdmissionControlV1(invocation, "stage:layout:pack-exact-host", 0);
  await withViteArtifactInventoryV1(workspace, "release", inventory, invocation, admission, async (artifact, control) => {
    await runOwnedCommand("repo", [
      "tools", "exec", "--light", "--language=en", "node", "--", join(ticket, "pages-guest-smoke.mjs"),
      artifact.path, managedGuest, guestRoot!,
    ], workspace, "stage:layout:verify-exact-guest", 0, {
      deadline: control, signal: control.signal, env: scriptInvocationEnvironment(invocation, environment),
    });
    await runOwnedCommand("repo", [
      "tools", "exec", "--light", "--language=en", "bun", "--", site, "candidate",
      "--build", relative(workspace, artifact.path), "--contribution", contribution,
      "--variants", "layout", "--destination", relative(workspace, destination),
    ], workspace, "stage:layout:pack-exact-host", 0, {
      deadline: control, signal: control.signal, env: scriptInvocationEnvironment(invocation, environment),
    });
  });
}
