import { strict as assert } from "node:assert";
import { basename, dirname, resolve } from "node:path";
import { stat } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [root, expectedDigest] = process.argv.slice(-2);
assert(root && expectedDigest);
const snapshot = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot");
const { storage } = await Bun.file(resolve(snapshot, "🔣️.json")).json();
const leasePath = pathToFileURL(resolve(snapshot, "🔒️lease/🟦️.ts")).href;
const { snapshotLeaseTakeV1, snapshotRequireLeaseV1 } = await import(leasePath);
const base = dirname(root);
const lane = basename(root);
const release = await snapshotLeaseTakeV1(base, lane, storage.lockSuffix);
assert(release, "Snapshot lane is already held");
try {
    snapshotRequireLeaseV1(release, base, lane, storage.lockSuffix);
    const receipt = await Bun.file(root + ".receipt.json").json();
    assert((await stat(root)).isDirectory());
    assert.equal(receipt.snapshotRoot, root);
    assert.equal(receipt.digest, expectedDigest);
    assert.equal(receipt.consistent, true);
    assert.equal(receipt.pending, 0);
    const keepAlive = setInterval(() => {}, 60_000);
    try {
        await new Promise<void>(done => {
            process.once("SIGINT", done);
            process.once("SIGTERM", done);
            console.log(JSON.stringify({ root, digest: expectedDigest, pid: process.pid }));
        });
    } finally {
        clearInterval(keepAlive);
    }
} finally {
    release();
}
