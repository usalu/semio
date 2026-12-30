/** 📍️ Pins browser evidence to the exact authored publication and optimized core. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const digest = /^[a-f0-9]{64}$/u;
const corePath = "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin";

/** 🪪️ Reads the audited site identity against an independent native digest. */
export function readAuthoredSiteAuditV1(path, expectedCoreSha256) {
  return parseAuthoredSiteAuditV1(JSON.parse(readFileSync(path, "utf8")), expectedCoreSha256);
}

/** 🧾️ Checks an already captured audit without rereading its source path. */
export function parseAuthoredSiteAuditV1(audit, expectedCoreSha256) {
  const core = audit?.core;
  if (!digest.test(expectedCoreSha256 ?? "") || core?.sha256 !== expectedCoreSha256 ||
      core.path !== corePath || !["gzip", "split-gzip"].includes(core.format) ||
      !Number.isSafeInteger(core.bytes) || core.bytes < 8 || core.bytes > 1_000_000_000 ||
      !digest.test(audit.candidateReceiptSha256) || !digest.test(audit.runtimeManifestSha256)) {
    throw Error("The authored-site audit must match the independently verified native core and canonical site route");
  }
  return audit;
}

/** 🛰️ Reads the exact pinned publication and returns its verified runtime routing manifest. */
export async function checkAuthoredSitePinsV1(base, audit) {
  const origin = new URL(base);
  if (origin.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(origin.hostname) ||
      origin.pathname !== "/" || origin.search || origin.hash || origin.username || origin.password) {
    throw Error("Authored-site verification requires its explicit loopback root");
  }
  const pins = [["/.semio-site.json", audit.candidateReceiptSha256], ["/semio-site.json", audit.runtimeManifestSha256]];
  const [, manifest] = await Promise.all(pins.map(async ([path, expected]) => {
    if (!digest.test(expected ?? "")) throw Error(`Missing audit pin for ${path}`);
    const response = await fetch(new URL(path, origin), { cache: "no-store", redirect: "error", signal: AbortSignal.timeout(10_000) });
    if (!response.ok) throw Error(`Site receipt request ${path} answered ${response.status}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    if (createHash("sha256").update(bytes).digest("hex") !== expected) throw Error(`Site receipt differs from audit: ${path}`);
    return bytes;
  }));
  return JSON.parse(new TextDecoder().decode(manifest));
}
