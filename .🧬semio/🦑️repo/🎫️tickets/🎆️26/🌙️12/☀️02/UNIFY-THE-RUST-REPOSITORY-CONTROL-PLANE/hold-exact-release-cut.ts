/** 🧷 Retains an exact registered Source through its acceptance lifetime. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspace, source, digest] = process.argv.slice(2);
assert(workspace && source && /^[a-f0-9]{64}$/.test(digest ?? ""));
const root = resolve(source);
const owner = join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const { withExistingCheckoutSnapshotV1 } = await import(pathToFileURL(owner).href);
const control = new AbortController();
await withExistingCheckoutSnapshotV1(resolve(workspace), root, control.signal, async snapshot => {
    assert.equal(snapshot.digest, digest);
    console.log(JSON.stringify({ pid: process.pid, source: snapshot.digest, root: snapshot.root }));
    await new Promise(finish => {
        const deadline = setTimeout(finish, 60 * 60 * 1000);
        const release = () => { clearTimeout(deadline); finish(); };
        process.once("SIGTERM", release);
    });
});
