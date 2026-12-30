import assert from "node:assert/strict";
import { createHash, randomUUID } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { installBimPages } from "./pages-install.ts";
import { openCandidate, writeCandidate } from "./site/compact-candidate.mjs";

const os = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const api = (path: string) => pathToFileURL(resolve(os, path)).href;
const { sitePromotionReceiptTextV1 } = await import(api("🌐️site/📤️publication/🟦️.ts"));
const { prepareStaticSiteInstallationV1, installPreparedStaticSiteV1, withStaticSitePublicationLockV1 } = await import(api("🚚️distribution/🌐️static-site/📤️installation/🟦️.ts"));
const hash = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
const temporary = join(import.meta.dirname, "🗑️generated"); await mkdir(temporary, { recursive: true });
const work = await mkdtemp(join(temporary, "pages-proof-"));
const candidate = join(temporary, "ci-" + randomUUID().slice(0, 8));
const rejected = candidate + "-collision";
const oversized = candidate + "-long";
try {
  const checkout = join(work, "p"), head = "a".repeat(40);
  await Promise.all(["objects", "refs"].map(folder => mkdir(join(checkout, ".git", folder), { recursive: true })));
  const gitHead = join(checkout, ".git", "HEAD");
  await writeFile(gitHead, head + "\n");
  const write = async (root: string, path: string, contents: string) => { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), contents); };
  const original: Record<string, string> = { "CNAME": "bim.semio-tech.com", "README.md": "readme", ".nojekyll": "", "index.html": "old", "release.json": "{}", "storage-worker.js": "dirty worker", "committed.a/asset": "committed", "current.b/asset": "current", "shared.c/asset": "shared" };
  await write(checkout, ".git/index", "index");
  for (const [path, content] of Object.entries(original)) await write(checkout, path, content);
  const files = Object.entries(original).map(([path, content]) => ({ path, bytes: Buffer.byteLength(content), sha256: hash(content), executable: false }));
  const baseline = { schema: "bim-pages-checkout/v1", root: checkout, head, indexSha256: hash("index"), currentTrees: ["current.b", "shared.c"], committedTrees: ["committed.a", "shared.c"], files };
  const baselinePath = join(work, "baseline.json"), baselineBytes = JSON.stringify(baseline); await writeFile(baselinePath, baselineBytes);
  const incoming: Record<string, string> = { ".nojekyll": "", "index.html": "new", "new.js": "managed" };
  const entries = Object.entries(incoming).map(([path, content]) => ({ path, bytes: Buffer.byteLength(content), sha256: hash(content) }));
  const receipt = sitePromotionReceiptTextV1(entries);
  const objects = Object.entries(incoming).map(([path, value]) => ({ path, source: Buffer.from(value) }));
  await writeCandidate(candidate, objects, { seal: Buffer.from(receipt) });
  const args = [candidate, checkout, baselinePath, hash(baselineBytes), hash(receipt)] as const;
  const plan = await installBimPages(...args, false); assert.equal(plan.retained, 6);
  await mkdir(checkout + ".publishing"); await assert.rejects(installBimPages(...args, false), /interrupted publication/); await rm(checkout + ".publishing", { recursive: true });
  await assert.rejects(installBimPages(candidate, checkout, baselinePath, "0".repeat(64), hash(receipt), false), /Baseline digest/);
  const collision = { path: "committed.a/asset", bytes: 5, sha256: hash("wrong") };
  const collisionReceipt = sitePromotionReceiptTextV1([...entries, collision]);
  await writeCandidate(rejected, [...objects, { path: collision.path, source: Buffer.from("wrong") }], { seal: Buffer.from(collisionReceipt) });
  await assert.rejects(installBimPages(rejected, checkout, baselinePath, hash(baselineBytes), hash(collisionReceipt), false), /collides with retained/);
  const tooLong = "nested/".repeat(3) + "b".repeat(100) + ".glb";
  assert.ok(join(checkout + ".publishing", "new", tooLong).length > 256);
  const longReceipt = sitePromotionReceiptTextV1([...entries, { path: tooLong, bytes: 1, sha256: hash("x") }]);
  await writeCandidate(oversized, [...objects, { path: tooLong, source: Buffer.from("x") }], { seal: Buffer.from(longReceipt) });
  await assert.rejects(installBimPages(oversized, checkout, baselinePath, hash(baselineBytes), hash(longReceipt), false), /path.*(?:limit|exceeds)|too long/i);
  await writeFile(gitHead, "b".repeat(40) + "\n");
  await assert.rejects(installBimPages(...args, false), /HEAD changed/);
  await writeFile(gitHead, head + "\n");
  await assert.rejects(installBimPages(candidate, checkout, baselinePath, hash(baselineBytes), "0".repeat(64), false), /digest differs/);
  const owned = join(candidate, ".semio-site.json");
  await writeFile(owned, "different seal");
  await assert.rejects(installBimPages(...args, false), /digest differs/);
  await writeFile(owned, receipt);
  const managed = (await openCandidate(candidate)).backingPath("new.js");
  await writeFile(managed, "tampered");
  await assert.rejects(installBimPages(...args, false), /object mismatch/);
  await writeFile(managed, "managed");
  await write(checkout, "extra", "changed"); await assert.rejects(installBimPages(...args, false), /Unexpected inventory/); await rm(join(checkout, "extra"));
  await write(checkout, "storage-worker.js", "changed"); await assert.rejects(installBimPages(...args, false), /Pages file changed/); await write(checkout, "storage-worker.js", original["storage-worker.js"]!);
  await write(checkout, ".git/index", "changed"); await assert.rejects(installBimPages(...args, false), /index changed/); await write(checkout, ".git/index", "index");
  await withStaticSitePublicationLockV1(checkout, async (root: string) => {
    const { staged } = await prepareStaticSiteInstallationV1(root); await write(staged, "index.html", "broken");
    await assert.rejects(installPreparedStaticSiteV1(root, { remove: ["index.html"], add: ["index.html"] }, { progress: () => { throw new Error("injected progress failure"); } }), /injected progress failure/);
  });
  assert.equal(await readFile(join(checkout, "index.html"), "utf8"), "old");
  await withStaticSitePublicationLockV1(checkout, async (root: string) => {
    const { staged } = await prepareStaticSiteInstallationV1(root); await write(staged, "index.html", "broken");
    await assert.rejects(installPreparedStaticSiteV1(root, { remove: ["index.html"], add: ["index.html"] }, { verify: async () => { throw new Error("injected verification failure"); } }), /injected verification failure/);
  });
  assert.equal(await readFile(join(checkout, "index.html"), "utf8"), "old");
  await withStaticSitePublicationLockV1(checkout, async (root: string) => {
    const { staged } = await prepareStaticSiteInstallationV1(root); await write(staged, "index.html", "canceled");
    const controller = new AbortController();
    await assert.rejects(installPreparedStaticSiteV1(root, { remove: ["index.html"], add: ["index.html"] }, {
      signal: controller.signal,
      verify: async () => {
        assert.equal(await readFile(join(root, "index.html"), "utf8"), "canceled");
        controller.abort(new Error("verification canceled"));
      },
    }), /verification canceled/);
  });
  assert.equal(await readFile(join(checkout, "index.html"), "utf8"), "old");
  assert.equal((await readdir(work)).includes("p.publishing"), false);
  await assert.rejects(installBimPages(...args, true), /complete Pages acceptance bundle/u);
  for (const [path, content] of Object.entries(original)) assert.equal(await readFile(join(checkout, path), "utf8"), content);
  assert.equal(await readFile(join(checkout, ".git/index"), "utf8"), "index");
  console.log("PASS: reviewed check, drift refusals, verification rollback and refusal to apply a candidate without release evidence");
} finally { await Promise.all([work, candidate, rejected, oversized].map(path => rm(path, { recursive: true, force: true }))); }
