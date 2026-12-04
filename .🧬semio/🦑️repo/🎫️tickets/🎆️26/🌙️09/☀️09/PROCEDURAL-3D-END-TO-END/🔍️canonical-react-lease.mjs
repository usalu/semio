/** 🪪️ Resolves only the explicitly named canonical serve and its private activation. */
import { createHash } from "node:crypto";
import { readFileSync, statSync } from "node:fs";
import { basename, isAbsolute, join, resolve } from "node:path";
import { processIdentityOfV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { readServeInstanceLeaseV1, serveInstanceLayoutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";
import { MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE, rewritePreview2ShimImportSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { validateReactLease } from "./🔍️watch-evidence.mjs";

/** 📜️ Reads cut candidates from one owned launch log; the serve lease proves the selection. */
export function recordedReactCuts(log) {
  const candidates = [...log.matchAll(/^\[snapshot\] source root (.+) digest ([a-f0-9]{64})\r?$/gmu)];
  const cuts = candidates.reverse()
    .filter(([, root, digest]) => isAbsolute(root) && basename(root) === digest.slice(0, 12))
    .map(([, , digest]) => digest);
  return [...new Set(cuts)];
}

export function canonicalReactInput(env) {
  const owner = env.SEMIO_PROBE_OWNER, logPath = env.SEMIO_PROBE_SERVE_LOG;
  const notBefore = Number(env.SEMIO_PROBE_SERVE_AFTER), cut = env.SEMIO_PROBE_SOURCE_CUT;
  if (!owner || !logPath || !isAbsolute(logPath) || resolve(logPath) !== logPath || !Number.isSafeInteger(notBefore) || notBefore <= 0 || !(cut === "live" || /^[a-f0-9]{64}$/.test(cut ?? ""))) throw Error("Set SEMIO_PROBE_OWNER, absolute SEMIO_PROBE_SERVE_LOG, SEMIO_PROBE_SERVE_AFTER (epoch ms), and SEMIO_PROBE_SOURCE_CUT (live or exact digest)");
  return { owner, logPath, notBefore, cut };
}

export function canonicalReactLease(workspace, input, previous) {
  const sourceCut = input.cut === "live" ? undefined : { version: 1, sourceDigest: input.cut };
  const layout = serveInstanceLayoutV1(workspace, input.owner, "generation3d", "prototype", sourceCut);
  const lease = readServeInstanceLeaseV1(layout);
  if (!lease || lease.state !== "serving") return undefined;
  let log, logModified;
  try { log = readFileSync(input.logPath, "utf8"); logModified = statSync(input.logPath).mtimeMs; } catch { return undefined; }
  const process = processIdentityOfV1(lease.pid);
  validateReactLease({ owner: input.owner, root: layout.root, notBefore: input.notBefore, logModified, alive: !!process, lease, log, previous: previous?.lease });
  if (!process || process.startMs > lease.startedAtMs || (previous && (previous.process.pid !== process.pid || previous.process.startMs !== process.startMs))) throw Error("Canonical React process identity changed");
  const receiptPath = join(layout.activation, ACTIVATION_RECEIPT_FILE);
  const receiptBytes = readFileSync(receiptPath);
  const receipt = readActivationReceipt(layout.activation);
  if (receipt.variant !== "generation3d" || receipt.profile !== "prototype") throw Error("Canonical React private activation identity mismatch");
  const receiptSha256 = createHash("sha256").update(receiptBytes).digest("hex");
  if (previous && previous.receiptSha256 !== receiptSha256) throw Error("Canonical React activation changed during the probe");
  return { input, layout, lease, process, receiptSha256 };
}

export function canonicalReactOrigin(lease) {
  const origin = new URL(lease.origin);
  if (origin.hostname === "0.0.0.0") origin.hostname = "127.0.0.1";
  return origin.origin;
}

export function canonicalInstalledBytes(path, bytes) {
  return path.endsWith(".js") ? Buffer.from(rewritePreview2ShimImportSource(Buffer.from(bytes).toString("utf8"), `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`)) : Buffer.from(bytes);
}
