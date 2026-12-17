/** 🔀 Applies only the isolated native lockfile delta to verified coordinator versions. */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

import { mergeTextV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts";

type Row = {
  path: string;
  state: string;
  snapshot: { sha256?: string };
  liveSha256: string;
  stageSha256: string;
  guardedBaseSha256: string;
};

const [report, stage, output] = Bun.argv.slice(2);
assert(report && stage && output);
const { items } = await Bun.file(report).json() as { items: Row[] };
const digest = (data: Uint8Array) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
const result = [];
for (const row of items.filter(row => row.path.endsWith("Cargo.lock") && row.state === "compare-before-landing")) {
  const sha = row.snapshot.sha256;
  assert(sha && /^[a-f0-9]{64}$/u.test(sha));
  const [base, draft, peer] = await Promise.all([
    readFile(resolve(row.path)),
    readFile(join(stage, "tree", row.path)),
    readFile(join(output, sha)),
  ]);
  assert.equal(digest(base), row.liveSha256);
  assert.equal(digest(base), row.guardedBaseSha256);
  assert.equal(digest(draft), row.stageSha256);
  assert.equal(digest(peer), sha);
  const merged = mergeTextV1(base, draft, peer);
  if (!merged.clean) {
    result.push({ path: row.path, peerSha256: sha, reason: merged.reason });
    continue;
  }
  const candidateSha256 = digest(merged.merged);
  await writeFile(join(output, candidateSha256), merged.merged, { flag: "wx" });
  result.push({ path: row.path, peerSha256: sha, candidateSha256 });
}
assert.equal(result.length, 3);
await writeFile(join(output, "locks.json"), JSON.stringify(result, null, 2), { flag: "wx" });
console.log(JSON.stringify(result));
