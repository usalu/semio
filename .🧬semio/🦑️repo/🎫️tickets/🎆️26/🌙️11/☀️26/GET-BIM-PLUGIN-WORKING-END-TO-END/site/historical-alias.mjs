import { createHash } from "node:crypto";
const digest = value => createHash("sha256").update(value).digest("hex");
const hex = (value, n) => typeof value === "string" && new RegExp("^[a-f0-9]{" + n + "}$", "u").test(value);

/** 🔐 Derives a complete alias set only from pinned historical descriptors and independently pinned inventory bytes. */
export async function deriveHistoricalAliasesV1({ baselineBytes, baselineSha256, releaseBytes, releaseSha256, cohort, readAsset }) {
  if (!Buffer.isBuffer(baselineBytes) || !hex(baselineSha256,64) || digest(baselineBytes)!==baselineSha256 || !Buffer.isBuffer(releaseBytes) || !hex(releaseSha256,64) || digest(releaseBytes)!==releaseSha256 || !["committed","current"].includes(cohort) || typeof readAsset!=="function") throw Error("Invalid pinned historical alias inputs");
  const baseline=JSON.parse(baselineBytes.toString("utf8")), release=JSON.parse(releaseBytes.toString("utf8")), trees=baseline[cohort==="committed"?"committedTrees":"currentTrees"];
  if (baseline.schema!=="bim-pages-checkout/v1" || !Array.isArray(baseline.files) || !Array.isArray(trees) || !trees.length || !Array.isArray(release.trees) || release.trees.length!==trees.length || new Set(trees).size!==trees.length || !trees.every(tree=>typeof tree==="string" && release.trees.includes("/"+tree+"/")) || !release.large || typeof release.large!=="object" || Array.isArray(release.large)) throw Error("Historical release does not match cohort");
  const aliases={}, paths={};
  for (const [path, prefix] of Object.entries(release.large)) {
    if (typeof path!=="string" || !path.startsWith("/") || path.slice(1).split("/").some(part=>!part || part==="." || part===".." || /[\\:\u0000-\u001f]/u.test(part)) || !trees.some(tree=>path.startsWith("/"+tree+"/")) || !(hex(prefix,16) || hex(prefix,64))) throw Error("Invalid historical asset");
    const rows=baseline.files.filter(row=>row?.path===path.slice(1));
    if (rows.length!==1 || !Number.isSafeInteger(rows[0].bytes) || rows[0].bytes<0 || !hex(rows[0].sha256,64) || !rows[0].sha256.startsWith(prefix)) throw Error("Historical asset inventory mismatch");
    const bytes=await readAsset(path.slice(1));
    if (!Buffer.isBuffer(bytes) || bytes.length!==rows[0].bytes || digest(bytes)!==rows[0].sha256) throw Error("Historical asset bytes mismatch");
    if (prefix.length===16) { if (aliases[prefix] && aliases[prefix]!==rows[0].sha256) throw Error("Ambiguous historical content prefix"); aliases[prefix]=rows[0].sha256; }
    paths[path]=rows[0].sha256;
  }
  return { aliases, paths };
}
