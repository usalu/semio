import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { verifyBimPagesCheckoutV1 } from "./pages-install.ts";
import { committedCohortHeadV1, expectedUpgradeCohortPinsV1, oldRootPinsV1, readCommittedRootV1 } from "./site/upgrade-custody.mjs";

const exec = promisify(execFile);
const digest = /^[a-f0-9]{64}$/u;
const commit = /^[a-f0-9]{40}$/u;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

const [name, pin, head, output, ...extra] = process.argv.slice(2);
const receiptName = /^pages-[a-z0-9-]+\.json$/u;
assert.ok(receiptName.test(name) && receiptName.test(output) && name !== output && digest.test(pin) && commit.test(head) && !extra.length,
  "Provide the prior baseline name and pin, reviewed checkout HEAD, and new baseline name");
const generated = join(import.meta.dirname, "🗑️generated");
const source = join(generated, name);
assert.ok((await lstat(source)).isFile(), "Expected the physical prior Pages baseline");
const bytes = await readFile(source);
assert.equal(sha(bytes), pin, "Prior Pages baseline changed");
const previous = JSON.parse(bytes.toString("utf8"));
assert.equal(previous.schema, "bim-pages-checkout/v1");
const root = previous.root;
assert.equal(root, "/Users/ueli/Documents/bim.semio-tech.com");
const committedHead = committedCohortHeadV1(previous);
const git = async (...args: string[]) => (await exec("repo", ["tools", "exec", "--light", "git", "--", "--no-optional-locks", "-C", root, ...args],
  { encoding: "utf8", maxBuffer: 1024 * 1024 })).stdout.trim();
assert.equal(await git("rev-parse", "--verify", "HEAD"), head, "Pages HEAD changed");
await git("merge-base", "--is-ancestor", committedHead, head);
assert.equal(await git("status", "--porcelain=v1", "--untracked-files=all"), "", "Expected a clean Pages checkout");

const indexPath = join(root, ".git", "index");
const next = { ...previous, head, indexSha256: sha(await readFile(indexPath)), committedHead };
await verifyBimPagesCheckoutV1(next);
for (const entry of (await oldRootPinsV1(next, "current")).values()) {
  const blob = await readCommittedRootV1(root, head, entry.path);
  assert.equal(sha(blob), entry.sha256, "The new HEAD differs from the reviewed current release at " + entry.path);
}
const before = await expectedUpgradeCohortPinsV1(previous, root);
const after = await expectedUpgradeCohortPinsV1(next, root);
assert.deepEqual(after, before, "Historical upgrade inputs changed");
assert.equal(await git("rev-parse", "--verify", "HEAD"), head, "Pages HEAD changed during review");
assert.equal(sha(await readFile(indexPath)), next.indexSha256, "Pages index changed during review");

const reviewed = Buffer.from(JSON.stringify(next, null, 2) + "\n");
await writeFile(join(generated, output), reviewed, { flag: "wx" });
console.log(JSON.stringify({ output, pin: sha(reviewed), head, indexSha256: next.indexSha256, committedHead, files: next.files.length, cohorts: after }));
