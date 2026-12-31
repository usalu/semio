import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { selectOwnedAssetV1 } from "./upgrade-owned.mjs";

const roots = ["index.html", "release.json", "storage-worker.js"];
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const exec = promisify(execFile);

/** 🔐 Reads committed root bytes through the repo-managed Git tool at an exact commit. */
export async function readCommittedRootV1(root, head, path, signal) {
  signal?.throwIfAborted();
  if (typeof root !== "string" || !root || !/^[a-f0-9]{40}$/u.test(head) || typeof path !== "string" || !path || path === "." || path === ".." || /[\\/\u0000-\u001f:]/u.test(path)) throw Error("Invalid committed root request");
  const { stdout } = await exec("repo", ["tools", "exec", "--light", "git", "--", "-C", root, "show", head + ":" + path], { encoding: "buffer", maxBuffer: 8 * 1024 * 1024, signal, env: { ...process.env, SEMIO_LANGUAGE: "en" } });
  signal?.throwIfAborted();
  return stdout;
}

/** 🗃️ Resolves the historical commit retained for upgrade coverage. */
export function committedCohortHeadV1(baseline) {
  const head = baseline?.committedHead === undefined ? baseline?.head : baseline.committedHead;
  if (!/^[a-f0-9]{40}$/u.test(head ?? "")) throw Error("Invalid committed cohort HEAD");
  return head;
}

/** 🧷 Resolves old root byte pins from the immutable commit or reviewed current inventory. */
export async function oldRootPinsV1(baseline, cohort, readGit, signal) {
  signal?.throwIfAborted();
  readGit ??= (head, path) => readCommittedRootV1(baseline.root, head, path, signal);
  if (!/^[a-f0-9]{40}$/u.test(baseline?.head) || !Array.isArray(baseline.files) || !["committed", "current"].includes(cohort)) throw Error("Invalid old root baseline");
  const result = new Map();
  for (const path of roots) {
    signal?.throwIfAborted();
    if (cohort === "committed") {
      const bytes = await readGit(committedCohortHeadV1(baseline), path);
      signal?.throwIfAborted();
      if (!Buffer.isBuffer(bytes) || !bytes.length) throw Error("Missing committed root " + path);
      result.set(path, { path, bytes: bytes.length, sha256: digest(bytes), executable: false });
    } else {
      const rows = baseline.files.filter(row => row?.path === path);
      if (rows.length !== 1 || !Number.isSafeInteger(rows[0].bytes) || rows[0].bytes < 1 || !/^[a-f0-9]{64}$/u.test(rows[0].sha256) || typeof rows[0].executable !== "boolean") throw Error("Invalid current root " + path);
      result.set(path, rows[0]);
    }
  }
  return result;
}

/** 🗂️ Derives both expected old receipts and asset range pins independently from the reviewed checkout. */
export async function expectedUpgradeCohortPinsV1(baseline, checkout, signal) {
 signal?.throwIfAborted();
 if (typeof checkout !== "string" || !checkout) throw Error("Missing old checkout");
 const read = path => {
  signal?.throwIfAborted();
  const parts = path.split("/");
  if (parts.some(part => !part || part === "." || part === ".." || /[\\:\u0000-\u001f]/u.test(part))) throw Error("Invalid old path");
  let name = checkout;
  for (const [index, part] of parts.entries()) { name = join(name, part); const info = lstatSync(name); if (info.isSymbolicLink() || (index === parts.length - 1 ? !info.isFile() : !info.isDirectory())) throw Error("Invalid old checkout entry"); }
  return readFileSync(name);
 };
 const result = [];
 for (const cohort of ["committed", "current"]) {
  const gitRead = (head, path) => readCommittedRootV1(checkout, head, path, signal);
  const roots = await oldRootPinsV1(baseline, cohort, gitRead, signal);
  let releaseBytes;
  if (cohort === "committed") releaseBytes = await gitRead(committedCohortHeadV1(baseline), "release.json");
  else {
   for (const pin of roots.values()) { const bytes = read(pin.path); if (bytes.length !== pin.bytes || digest(bytes) !== pin.sha256) throw Error("Old checkout root changed " + pin.path); }
   releaseBytes = read("release.json");
  }
  if (digest(releaseBytes) !== roots.get("release.json").sha256) throw Error("Old release changed");
  const release = JSON.parse(releaseBytes.toString("utf8"));
  const trees = baseline[cohort === "committed" ? "committedTrees" : "currentTrees"];
  if (!Array.isArray(trees) || !Array.isArray(release.trees) || release.trees.length !== trees.length || trees.some(tree => !release.trees.includes("/" + tree + "/"))) throw Error("Old release trees changed");
  const asset = selectOwnedAssetV1(release, baseline, trees, read);
  signal?.throwIfAborted();
  result.push({ cohort, oldReleaseSha256: roots.get("release.json").sha256, asset });
 }
 return result;
}
