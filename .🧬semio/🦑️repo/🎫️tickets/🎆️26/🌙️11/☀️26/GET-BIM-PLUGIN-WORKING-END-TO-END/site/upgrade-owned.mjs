import { createHash } from "node:crypto";

/** 🧾 Selects a fully verified old release asset from the pinned inventory. */
export function selectOwnedAssetV1(release, baseline, trees, read) {
  if (!Array.isArray(release?.trees) || !Array.isArray(trees) || !trees.length || !Array.isArray(baseline?.files) || !release.large || typeof release.large !== "object" || Array.isArray(release.large)) throw Error("Invalid old asset inputs");
  const sha = bytes => createHash("sha256").update(bytes).digest("hex");
  const candidates = [];
  for (const [path, prefix] of Object.entries(release.large)) {
    if (typeof path !== "string" || !path.startsWith("/") || path.split("/").slice(1).some(part => !part || part === "." || part === ".." || /[\\:\u0000-\u001f]/u.test(part)) || !/^(?:[a-f0-9]{16}|[a-f0-9]{64})$/u.test(prefix) || !trees.some(tree => path.startsWith("/" + tree + "/")) || !release.trees.some(tree => path.startsWith(tree))) continue;
    const rows = baseline.files.filter(row => row?.path === path.slice(1));
    if (rows.length !== 1) throw Error("Ambiguous old asset inventory");
    const row = rows[0];
    if (!Number.isSafeInteger(row.bytes) || row.bytes < 16 || !/^[a-f0-9]{64}$/u.test(row.sha256) || !row.sha256.startsWith(prefix)) continue;
    candidates.push({ path, row });
  }
  candidates.sort((a, b) => a.row.bytes - b.row.bytes || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
  if (!candidates.length) throw Error("No owned old release asset");
  const { path, row } = candidates[0], bytes = read(path.slice(1));
  if (!Buffer.isBuffer(bytes) || bytes.length !== row.bytes || sha(bytes) !== row.sha256) throw Error("Old asset bytes changed");
  return { path, sha256: row.sha256, bytes: row.bytes, rangeSha256: sha(bytes.subarray(0, 16)) };
}

/** 🗝️ Selects the exact verified descriptor value used by the prior worker's cache. */
export function oldAssetCacheKeyV1(release, asset) {
  const key = release?.large?.[asset?.path];
  if (typeof key !== "string" || !/^(?:[a-f0-9]{16}|[a-f0-9]{64})$/u.test(key) || typeof asset?.sha256 !== "string" || !/^[a-f0-9]{64}$/u.test(asset.sha256) || !asset.sha256.startsWith(key)) throw Error("Old cache key differs from verified asset");
  return key;
}
