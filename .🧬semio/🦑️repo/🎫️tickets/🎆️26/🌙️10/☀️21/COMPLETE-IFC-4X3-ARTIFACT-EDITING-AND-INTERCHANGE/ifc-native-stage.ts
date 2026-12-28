/** 🚚️ Installs the accepted component release over the verified IFC proof of concept. */
import assert from "node:assert/strict";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectIfcPagesCandidate } from "./ifc-pages-size.ts";

const [candidateArgument, checkoutArgument, prototypeDigest, nativeDigest] = process.argv.slice(2);
assert.ok(candidateArgument && checkoutArgument && prototypeDigest && nativeDigest, "Pass the accepted candidate, checkout and both verified inventory digests");
const { root: candidate } = await inspectIfcPagesCandidate(candidateArgument);
const checkout = resolve(checkoutArgument);
const prototypeReceipt = ".ifc-poc.json";
const nativeReceipt = ".semio-site.json";
const protectedNames = new Set([".git", "readme.md", prototypeReceipt, nativeReceipt]);
const installation = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts")).href);

type Asset = { path: string; bytes: number; sha256: string };
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");

/** 🧾️ Reads an inventory and verifies every listed file and ancestor. */
async function verifyInventory(root: string, marker: string, expected: string): Promise<Asset[]> {
  const markerPath = join(root, marker);
  const markerInfo = await lstat(markerPath);
  assert.ok(markerInfo.isFile() && !markerInfo.isSymbolicLink(), markerPath);
  const data = await readFile(markerPath);
  assert.equal(digest(data), expected, marker);
  const receipt = JSON.parse(data.toString("utf8")) as { version: number; build?: string; files: Asset[] };
  assert.equal(receipt.version, 1);
  if (marker === prototypeReceipt) assert.equal(receipt.build, "ifc-proof-of-concept");
  assert.ok(Array.isArray(receipt.files) && receipt.files.length > 0);
  assert.ok(receipt.files.every(asset => !asset.path.split("/").some(part => protectedNames.has(part.toLowerCase()))));
  assert.equal(new Set(receipt.files.map(asset => asset.path.toLowerCase())).size, receipt.files.length);
  await verifyAssets(root, receipt.files);
  return [...receipt.files, { path: marker, bytes: data.length, sha256: expected }];
}

/** 🔍️ Checks regular file contents without retaining large browser assets in memory. */
async function verifyAssets(root: string, assets: readonly Asset[]): Promise<void> {
  for (const asset of assets) {
    let path = root;
    const parts = asset.path.split("/");
    for (const [index, part] of parts.entries()) {
      assert.ok(part && part !== "." && part !== ".." && !/[\\:\0]/u.test(part));
      const markedReceipt = parts.length === 1 && (part === nativeReceipt || part === prototypeReceipt);
      assert.ok(markedReceipt || !protectedNames.has(part.toLowerCase()), part);
      path = join(path, part);
      const info = await lstat(path);
      assert.ok(!info.isSymbolicLink() && (index === parts.length - 1 ? info.isFile() : info.isDirectory()), path);
    }
    const hash = createHash("sha256");
    let bytes = 0;
    for await (const chunk of createReadStream(path)) {
      bytes += chunk.length;
      hash.update(chunk);
    }
    assert.equal(bytes, asset.bytes, asset.path);
    assert.equal(hash.digest("hex"), asset.sha256, asset.path);
  }
}

const release = await verifyInventory(candidate, nativeReceipt, nativeDigest);
assert.ok(release.some(asset => asset.path === "index.html"));
const publishesCname = release.some(asset => asset.path === "CNAME");
if (publishesCname) assert.equal((await readFile(join(candidate, "CNAME"), "utf8")).trim(), "ifc.semio-tech.com");
const ordered = [...release.filter(asset => asset.path !== "index.html"), release.find(asset => asset.path === "index.html")!];
await installation.withStaticSitePublicationLockV1(checkout, async (root: string) => {
  assert.equal(root, checkout, "Pages checkout must use its canonical path");
  await installation.recoverStaticSite(root);
  const prototype = await verifyInventory(root, prototypeReceipt, prototypeDigest);
  const plan = {
    remove: prototype.filter(asset => publishesCname || asset.path !== "CNAME").map(asset => asset.path),
    add: ordered.map(asset => asset.path),
  };
  installation.assertStaticSiteInstallationPathsV1(root, [...plan.remove, ...plan.add]);
  const { staged } = await installation.prepareStaticSiteInstallationV1(root);
  try {
    for (const asset of ordered) {
      const target = join(staged, asset.path);
      await mkdir(dirname(target), { recursive: true });
      await copyFile(join(candidate, asset.path), target, constants.COPYFILE_EXCL);
    }
    await verifyAssets(staged, ordered);
    await verifyAssets(root, prototype);
    await installation.installPreparedStaticSiteV1(root, plan);
  } catch (error) {
    await installation.recoverStaticSite(root);
    throw error;
  }
  await verifyAssets(root, ordered);
});
console.log(JSON.stringify({ checkout, files: release.length, receiptSha256: nativeDigest }));
