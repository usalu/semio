/** 🚚️ Installs the accepted component release over the verified IFC proof of concept. */
import assert from "node:assert/strict";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import * as installation from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { IFC_PAGES_REQUIRED_MARKERS, inspectIfcPagesCandidate } from "./ifc-pages-size.ts";

const prototypeReceipt = ".ifc-poc.json";
const nativeReceipt = SITE_MANIFEST;
const protectedNames = new Set([".git", "readme.md", prototypeReceipt, nativeReceipt]);

type Asset = { path: string; bytes: number; sha256: string };
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");

/** 🧾️ Reads an inventory and verifies every listed file and ancestor. */
async function verifyPrototypeInventory(root: string, expected: string, signal?: AbortSignal): Promise<Asset[]> {
  const marker = prototypeReceipt;
  const markerPath = join(root, marker);
  const markerInfo = await lstat(markerPath);
  assert.ok(markerInfo.isFile() && !markerInfo.isSymbolicLink(), markerPath);
  const data = await readFile(markerPath);
  assert.equal(digest(data), expected, marker);
  const receipt = JSON.parse(data.toString("utf8")) as { version: number; build?: string; files: Asset[] };
  assert.equal(receipt.version, 1);
  assert.equal(receipt.build, "ifc-proof-of-concept");
  assert.ok(Array.isArray(receipt.files) && receipt.files.length > 0);
  assert.ok(receipt.files.every(asset => !asset.path.split("/").some(part => protectedNames.has(part.toLowerCase()))));
  assert.equal(new Set(receipt.files.map(asset => asset.path.toLowerCase())).size, receipt.files.length);
  await verifyAssets(root, receipt.files, signal);
  return [...receipt.files, { path: marker, bytes: data.length, sha256: expected }];
}

/** 🔍️ Checks regular file contents without retaining large browser assets in memory. */
async function verifyAssets(root: string, assets: readonly Asset[], signal?: AbortSignal): Promise<void> {
  for (const asset of assets) {
    signal?.throwIfAborted();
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
    for await (const chunk of createReadStream(path, { signal })) {
      bytes += chunk.length;
      hash.update(chunk);
    }
    assert.equal(bytes, asset.bytes, asset.path);
    assert.equal(hash.digest("hex"), asset.sha256, asset.path);
  }
}

type NativeStageInput = Readonly<{ candidate: string; checkout: string; prototypeDigest: string; nativeDigest: string }>;
type NativeStageOptions = Readonly<{ signal?: AbortSignal; progress?: (done: number, total: number, path: string) => void }>;

async function verifyDomain(root: string): Promise<void> {
  const path = join(root, "CNAME");
  const info = await lstat(path);
  assert.ok(info.isFile() && !info.isSymbolicLink(), path);
  assert.equal((await readFile(path, "utf8")).trim(), "ifc.semio-tech.com", "Pages custom domain changed");
}

async function prototypeExists(root: string): Promise<boolean> {
  try {
    await lstat(join(root, prototypeReceipt));
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
    throw error;
  }
}

/** 🚚️ Installs the producer-pinned native candidate under the checkout's existing publication owner. */
export async function stageNativeIfcPagesV1(input: NativeStageInput, options: NativeStageOptions = {}) {
  const { prototypeDigest, nativeDigest } = input;
  const { signal, progress } = options;
  assert.ok([prototypeDigest, nativeDigest].every(value => /^[a-f0-9]{64}$/u.test(value)), "Pass both exact inventory digests");
  signal?.throwIfAborted();
  const { root: candidate, count } = await inspectIfcPagesCandidate(input.candidate);
  const checkout = resolve(input.checkout);
  const native = await readSitePromotionCandidateV1(candidate, nativeDigest, signal);
  const marker = await lstat(join(candidate, nativeReceipt));
  const release = [...native.files, { path: nativeReceipt, bytes: marker.size, sha256: nativeDigest }];
  const listed = new Set(native.files.map(asset => asset.path));
  for (const marker of IFC_PAGES_REQUIRED_MARKERS) assert.ok(listed.has(marker), "unlisted Pages marker " + marker);
  assert.equal(count, release.length, "Candidate contains files outside the native inventory");
  const entry = release.find(asset => asset.path === "index.html");
  assert.ok(entry, "Native Pages candidate has no index.html");
  const publishesCname = release.some(asset => asset.path === "CNAME");
  if (publishesCname) await verifyDomain(candidate);
  const ordered = [...release.filter(asset => asset !== entry), entry];
  const alreadyInstalled = await installation.withStaticSitePublicationLockV1(checkout, async root => {
    assert.equal(root, checkout, "Pages checkout must use its canonical path");
    signal?.throwIfAborted();
    await installation.recoverStaticSite(root);
    const verifyInstalled = async () => {
      await verifyAssets(root, ordered, signal);
      await verifyDomain(root);
    };
    if (!await prototypeExists(root)) {
      await verifyInstalled();
      return true;
    }
    const prototype = await verifyPrototypeInventory(root, prototypeDigest, signal);
    if (!publishesCname) await verifyDomain(root);
    const plan = {
      remove: prototype.filter(asset => publishesCname || asset.path !== "CNAME").map(asset => asset.path),
      add: ordered.map(asset => asset.path),
    };
    installation.assertStaticSiteInstallationPathsV1(root, [...plan.remove, ...plan.add]);
    const { staged } = await installation.prepareStaticSiteInstallationV1(root);
    try {
      for (const asset of ordered) {
        signal?.throwIfAborted();
        const target = join(staged, asset.path);
        await mkdir(dirname(target), { recursive: true });
        await copyFile(join(candidate, asset.path), target, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
      }
      await verifyAssets(staged, ordered, signal);
      await verifyAssets(root, prototype, signal);
      await installation.installPreparedStaticSiteV1(root, plan, { signal, progress, verify: verifyInstalled });
      return false;
    } catch (error) {
      await installation.recoverStaticSite(root);
      throw error;
    }
  });
  return { checkout, files: release.length, receiptSha256: nativeDigest, alreadyInstalled };
}

if (import.meta.main) {
  const [candidate, checkout, prototypeDigest, nativeDigest, ...extra] = process.argv.slice(2);
  assert.ok(candidate && checkout && prototypeDigest && nativeDigest && extra.length === 0, "Pass the accepted candidate, checkout and both verified inventory digests");
  const control = new AbortController();
  const cancel = () => control.abort();
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    const report = await stageNativeIfcPagesV1({ candidate, checkout, prototypeDigest, nativeDigest }, {
      signal: control.signal,
      progress: (done, total) => {
        if (done === 1 || done === total || done % 64 === 0) console.error(`[ifc-stage] ${done}/${total} files installed`);
      },
    });
    console.log(JSON.stringify(report));
  } catch (error) {
    if (!control.signal.aborted) throw error;
    process.exitCode = 130;
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}
