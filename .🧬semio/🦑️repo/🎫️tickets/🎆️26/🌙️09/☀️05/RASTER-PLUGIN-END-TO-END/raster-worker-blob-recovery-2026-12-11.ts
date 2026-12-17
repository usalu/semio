import assert from "node:assert/strict";
import { open, realpath, statfs } from "node:fs/promises";
import { join, resolve } from "node:path";
import { cacheAreaHomeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import { RemoteExecutionBlobCacheV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts";

const workspace = await realpath(process.cwd());
const owner = cacheAreaHomeV1(workspace, "remote-execution-worker");
const directory = await realpath(join(owner.directory, "blobs"));
assert.equal(directory, resolve(workspace, ".cache/b/d/m/remote-execution/blobs"));
const write = process.argv.includes("--write");
const limit = 7 * 1024 ** 3;
const control = new AbortController();
process.once("SIGINT", () => control.abort());
process.once("SIGTERM", () => control.abort());

const root = await open(directory, "r");
try {
    const identity = await root.stat({ bigint: true });
    const check = () => control.signal.throwIfAborted();
    const reader = {
        async run<T>(step: () => T | Promise<T>): Promise<T> {
            check();
            const current = await root.stat({ bigint: true });
            assert.equal(current.dev, identity.dev);
            assert.equal(current.ino, identity.ino);
            assert.equal(await realpath(directory), directory);
            const result = await step();
            check();
            return result;
        },
    };
    const before = await statfs(workspace, { bigint: true });
    const cache = new RemoteExecutionBlobCacheV1(directory, undefined as never, limit);
    const entries = await cache.prune(!write, { reader, signal: control.signal });
    const after = await statfs(workspace, { bigint: true });
    console.log(JSON.stringify({
        executed: write,
        limit,
        entries,
        hostFreeBefore: String(before.bavail * before.bsize),
        hostFreeAfter: String(after.bavail * after.bsize),
    }));
} finally {
    await root.close();
}
