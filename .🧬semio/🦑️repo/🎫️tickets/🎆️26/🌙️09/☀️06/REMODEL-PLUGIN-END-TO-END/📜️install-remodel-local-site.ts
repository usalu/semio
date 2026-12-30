/** 📦️ Promotes an authenticated authored Remodel site after its complete browser verification. */
import { createHash } from "node:crypto";
import { lstat, readFile, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, relative, sep } from "node:path";
import { promoteSiteV1, readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import siteSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { readRemodelBrowserEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";
import { selectLocalRecoveryTargetV1 } from "./🧪️remodel-live-journey/📜️local-recovery.mjs";
import { planRemodelAdoptionsV1 } from "./📜️plan-remodel-adoptions.ts";

const domain = "remodel.semio-tech.com";
const siteLimits = siteSchema["x-semio-host-limits"];

async function install(args: readonly string[]): Promise<void> {
  const [candidatePath, receiptSha256, evidencePath, targetPath, option] = args;
  if (!candidatePath || !receiptSha256 || !/^[0-9a-f]{64}$/u.test(receiptSha256) || !evidencePath || !targetPath || (option !== undefined && option !== "--dry-run") || args.length > 5) {
    throw Error("Usage: install-remodel-local-site.ts <candidate> <receipt-sha256> <browser-verification-output> <Pages-checkout> [--dry-run]");
  }
  const expectedCore = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
  if (!expectedCore || !/^[0-9a-f]{64}$/u.test(expectedCore)) throw Error("Set SEMIO_REMODEL_EXPECTED_CORE_SHA256 to the independently authenticated native core digest");
  const [candidate, untrustedEvidence, destination, generated] = await Promise.all([
    realpath(candidatePath), realpath(evidencePath), realpath(targetPath), realpath(join(import.meta.dir, "🗑️generated")),
  ]);
  const subpath = relative(generated, untrustedEvidence);
  if (!subpath || subpath === ".." || subpath.startsWith(".." + sep) || isAbsolute(subpath)) throw Error("Use the ticket's exact browser verification output");
  const cname = join(destination, "CNAME");
  if (basename(destination) !== domain || !(await lstat(cname)).isFile() || (await readFile(cname, "utf8")).trim() !== domain) {
    throw Error("Use the existing Remodel Pages checkout");
  }
  const controller = new AbortController(), { signal } = controller;
  const abort = () => controller.abort();
  process.once("SIGINT", abort);
  process.once("SIGTERM", abort);
  try {
    const audit = await readRemodelBrowserEvidenceV1(untrustedEvidence, receiptSha256, expectedCore, signal);
    const view = await readSitePromotionCandidateV1(candidate, receiptSha256, signal);
    const byPath = new Map(view.files.map(file => [file.path, file]));
    if (view.release !== undefined || byPath.get("semio-site.json")?.sha256 !== audit.runtimeManifestSha256 || byPath.get(".nojekyll")?.bytes !== 0 || !byPath.has("404.html")) {
      throw Error("The candidate is not the browser-verified authored Remodel site");
    }
    const manifestBytes = await readFile(join(candidate, "semio-site.json"), { signal });
    if (createHash("sha256").update(manifestBytes).digest("hex") !== audit.runtimeManifestSha256 ||
      selectLocalRecoveryTargetV1(JSON.parse(manifestBytes.toString("utf8"))).path !== audit.core.recoveryPath) {
      throw Error("The candidate recovery route differs from the verified runtime manifest");
    }
    const adopt = await planRemodelAdoptionsV1({ candidate, receiptSha256, destination });
    signal.throwIfAborted();
    const report = await promoteSiteV1({ candidate, receiptSha256, destination, adopt, dryRun: option === "--dry-run", signal,
      limits: siteLimits, checkCheckoutBudget: true,
      progress: (_path, completed, total) => { if (completed === total || completed % 64 === 0) console.log(`Installed ${completed} of ${total} Pages paths`); },
    });
    console.log(JSON.stringify({ receiptSha256, coreSha256: expectedCore, dryRun: report.dryRun, files: report.files.length, written: report.written.length,
      removed: report.removed.length, unchanged: report.unchanged.length, adopted: adopt.length, siteBytes: report.totalBytes, checkout: report.checkout }, null, 2));
  } finally {
    process.off("SIGINT", abort);
    process.off("SIGTERM", abort);
  }
}

if (import.meta.main) await install(process.argv.slice(2));
