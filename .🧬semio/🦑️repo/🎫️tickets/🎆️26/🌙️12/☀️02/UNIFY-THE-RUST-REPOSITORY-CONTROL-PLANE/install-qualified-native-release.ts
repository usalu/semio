/** 📦 Activates an already qualified release through the repository installation owner. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { withReleaseInstallationInvocation } from "./with-release-installation.ts";

const [workspace, executable, source] = process.argv.slice(2);
assert(workspace && executable && /^[a-f0-9]{64}$/.test(source ?? ""));
const root = resolve(workspace);
const binary = resolve(executable);
const receiptPath = join(dirname(binary), "release-source.json");
const [receipt, bytes] = await Promise.all([readFile(receiptPath), readFile(binary)]);
const sha = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const release = JSON.parse(receipt.toString("utf8"));
const expectedRelease = { binaryDigest: sha(bytes), receiptDigest: sha(receipt) };
assert.equal(release.source, source);
assert.deepEqual(release.binary, { name: "repo", sha256: expectedRelease.binaryDigest, bytes: bytes.length });

const owner = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp");
const { installNativeRepoV1 } = await import(pathToFileURL(join(owner, "📥️installation/🟦️.ts")).href);
const modules = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules");
const framework = join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript");
const { createIssuedResourceControlV1 } = await import(pathToFileURL(join(framework, "🧭️routing/🟦️.ts")).href);
const proofModule = "📚️library/🧪️testing/📦️installed-frontend/🟦️.ts";
const { captureInstalledFrontendProofV1 } = await import(pathToFileURL(join(modules, proofModule)).href);
await withReleaseInstallationInvocation(root, async invocation => {
    await installNativeRepoV1({ root: owner, repoRoot: root, invocation, expectedRelease });
    const control = createIssuedResourceControlV1(invocation, "release:installed-proof", 0);
    const proof = await captureInstalledFrontendProofV1(root, control, { ...process.env, SEMIO_BUILD_MODE: "release" });
    assert.equal(proof.executable.digest, expectedRelease.binaryDigest);
    assert(proof.releaseReceipt && proof.dispatcher);
    assert.equal(proof.releaseReceipt.digest, expectedRelease.receiptDigest);
    assert.equal(JSON.parse(proof.releaseReceipt.text ?? "").source, source);
    console.log(JSON.stringify({ source, ...expectedRelease,
        dispatcher: proof.dispatcher.path, executable: proof.executable.path, activation: proof.receipt.path,
    }));
});
