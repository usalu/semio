/** 🔀 Compares a staged draw candidate with the coordinator from the local checked-in bytes. */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { mergeTextV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts";

const [directory] = Bun.argv.slice(2);
assert(directory);
const expected = await Bun.file(join(directory, "head-input.json")).json() as {
  head: string;
  items: { path: string; peerSha256: string; headSha256: string; stageSha256: string }[];
};
const hash = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
async function verified(digest: string) {
  assert(/^[a-f0-9]{64}$/u.test(digest));
  const result = await readFile(join(directory!, digest));
  assert.equal(hash(result), digest);
  return result;
}
const results = [];
for (const item of expected.items) {
  const [base, draft, peer] = await Promise.all([
    verified(item.headSha256), verified(item.stageSha256), verified(item.peerSha256),
  ]);
  const result = mergeTextV1(base, draft, peer);
  if (!result.clean) {
    results.push({ ...item, outcome: result.reason });
    continue;
  }
  const digest = hash(result.merged);
  if (![item.headSha256, item.stageSha256, item.peerSha256].includes(digest)) {
    await writeFile(join(directory, digest), result.merged, { flag: "wx" });
  }
  results.push({ ...item, outcome: "clean", mergedSha256: digest });
}
await writeFile(join(directory, "head-result.json"), JSON.stringify({ head: expected.head, results }, null, 2), { flag: "wx" });
console.log(JSON.stringify(results.map(({ path, outcome }) => ({ path, outcome }))));
