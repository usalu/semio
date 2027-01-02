import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFile, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { publishStaticSite, type StaticSiteReceipt } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { packStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import { readRasterEngineAssetsV1 } from "./release/engine-assets.ts";
import { assertRasterEngineEvidenceV1, rasterPreviewReadmeV1 } from "./release/engine-evidence.ts";
import { siteEvidenceErrors } from "./release/evidence.ts";
import { assertRasterLicenseSourceV1, rasterNativeLockPathV1, readRasterSourceRosterV1 } from "./release/license-source.ts";
import { noticeText, type NoticeSources } from "./release/notices.ts";
import { RUST_STANDARD_NOTICE, siteNoticeErrors } from "./release/laws.ts";
import { assertPublishableSiteV1 } from "./release/optimization.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { assertRasterReleaseProvenanceV1, provenanceTextV1 } from "./release/provenance.ts";
import { releasePrivacyPolicyV1, scanSiteV1 } from "./release/privacy.ts";
import { runRasterAcceptancePhaseV1 } from "./raster-acceptance-phase.ts";
import { copyRasterPromotionV1, retainRasterProof, verifyRasterProofFiles } from "./raster-proof-retention.ts";
import { completeRasterStage, parseRasterStageArgs } from "./raster-stage-flow.ts";

const { distribution, checkout, proofOnly, prepareOnly, baseline: baselinePath } = parseRasterStageArgs(process.argv.slice(2));
assert.ok(proofOnly || !process.env.RASTER_SCENARIOS, "Site publication requires the full Raster browser gate");
const baseline: StaticSiteReceipt | undefined = baselinePath ? JSON.parse(await readFile(resolve(baselinePath), "utf8")) : undefined;

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
const materials: Pick<NoticeSources, "inventory" | "sysroot" | "typst"> & { componentSha256: string; componentSource?: string; locks?: Readonly<Record<string, string>>; engineAssets?: Readonly<Record<string, string>>; unlocked?: boolean } = proofOnly ? { inventory: { source: sourceOffer, crates: [], embedded: [] }, sysroot: "", typst: "", componentSha256: "" } : JSON.parse(await readFile(join(generated, "raster-release-inventory.json"), "utf8"));
let provenanceNotice = "";
let provenanceSource: string | undefined;
if (!proofOnly) {
  const provenance: unknown = JSON.parse(await readFile(join(generated, "raster-provenance.json"), "utf8"));
  assertRasterReleaseProvenanceV1(provenance, materials.componentSource);
  provenanceNotice = provenanceTextV1(provenance);
  provenanceSource = provenance.componentSource;
}
const site = sites.raster;
const cname = await readFile(join(resolve(checkout), "CNAME"));
assert.equal(cname.toString("utf8").trim(), site.host);
const readmePath = join(resolve(checkout), "README.md");
const readme = await readFile(readmePath, "utf8");
const { url, licence } = materials.inventory.source;
assert.equal(url, sourceOffer.url, "Raster source offer URL differs from its configured value");
assert.equal(licence, sourceOffer.licence, "Raster source offer licence differs from its configured value");
const sourceLink = `[Source code (${licence})](${url})`;
const releaseReadme = rasterPreviewReadmeV1(proofOnly, readme, sourceLink);
await mkdir(generated, { recursive: true });

const generatedReal = await realpath(generated);
const ticketReal = await realpath(fileURLToPath(new URL("../", import.meta.url)));
assert.equal(generatedReal, join(ticketReal, "🗑️generated"), "Generated output must stay inside the ticket");
assert.ok(generatedReal.startsWith(ticketReal + sep));

const work = await mkdtemp(join(generated, "r-"));
const packed = join(work, "p"), candidate = join(work, "c");
const controller = new AbortController();
const stop = () => controller.abort(new Error("Raster release staging cancelled"));
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  const image = await readFile(join(workspace, site.image));
  const signal = controller.signal;
  const expectedPreviousReceiptSha256 = proofOnly ? undefined : await readFile(join(resolve(checkout), ".static-site.json"), { signal })
    .then(bytes => createHash("sha256").update(bytes).digest("hex"))
    .catch((error: NodeJS.ErrnoException) => {
      if (error.code === "ENOENT") return null;
      throw error;
    });
  const report = (label: string, done: number, total: number) => {
    if (done % 100 === 0 || done === total) console.log(`${label} ${done}/${total}`);
  };
  const moduleRoute = join("🔌️plugin-modules", "🖨️raster");
  const distributionModule = join(resolve(distribution), moduleRoute);
  let inputReceipt: Buffer | undefined;
  if (!proofOnly) {
    assert.ok(!materials.unlocked, "A publication needs a license inventory read from locked dependencies");
    inputReceipt = await readFile(join(distributionModule, "🧾️receipt.json"), { signal });
    const sourceRoster = await readRasterSourceRosterV1(distributionModule, signal);
    assertRasterLicenseSourceV1(materials.componentSha256, materials.locks?.[rasterNativeLockPathV1], JSON.parse(inputReceipt.toString("utf8")), sourceRoster);
    assertRasterEngineEvidenceV1(false, materials.engineAssets, await readRasterEngineAssetsV1(resolve(distribution), signal));
  }
  const promotion = process.env.RASTER_PROMOTION_RECEIPT;
  if (promotion) await copyRasterPromotionV1(resolve(distribution), packed, promotion, signal);
  else await packStaticSite({
    source: resolve(distribution), out: packed, signal,
    sourceArtifactOwner: proofOnly ? undefined : "os-dev:local-site:raster:react",
    progress: ({ done, total }) => report("Pack", done, total),
  });
  await copyFile(join(workspace, "LICENSE.md"), join(packed, "LICENSE.md"));
  /** 🧾️ A local proof is never published, so it carries a placeholder in place of the license notices. */
  if (proofOnly) await writeFile(join(packed, "NOTICE.txt"), "Local proof only: no license notices. Never publish.\n");
  else {
    const notice = noticeText(packed, { ...materials, app: workspace, packages: [...site.packages] });
    await writeFile(join(packed, "NOTICE.txt"), notice + "\n" + provenanceNotice);
    await copyFile(join(materials.sysroot, "share", "doc", "rust", "COPYRIGHT-library.html"), join(packed, RUST_STANDARD_NOTICE));
  }
  await mkdir(join(candidate, ".git"), { recursive: true });
  await writeFile(join(candidate, "CNAME"), cname);
  const publication = { source: packed, site, image, signal, forbiddenWords: [userInfo().username] };
  const verified = await publishStaticSite({ ...publication, target: candidate, progress: ({ phase, done, total }) => report(phase, done, total) });
  const candidateManifest = await readFile(join(candidate, ".static-site.json"), { signal });
  assert.deepEqual(JSON.parse(candidateManifest.toString("utf8")), verified, "Candidate manifest differs from the verified pack receipt");
  const candidateManifestSha256 = createHash("sha256").update(candidateManifest).digest("hex");
  await writeFile(join(candidate, "README.md"), releaseReadme);
  if (!proofOnly) assert.deepEqual(siteNoticeErrors(candidate, materials.inventory), [], "Release license inventory");
  if (!proofOnly) assertRasterEngineEvidenceV1(false, materials.engineAssets, await readRasterEngineAssetsV1(candidate, signal));
  assert.deepEqual(siteEvidenceErrors(candidate), [], "Release Wasm provenance");
  if (inputReceipt) {
    const packedReceipt = await readFile(join(candidate, moduleRoute, "🧾️receipt.json"), { signal });
    assert.ok(inputReceipt.equals(packedReceipt), "Raster component receipt changed during static-site packing");
  }
  assert.deepEqual(scanSiteV1(candidate, releasePrivacyPolicyV1()), [], "Local paths, user names, e-mail addresses or source maps in the packed site");
  assertPublishableSiteV1(candidate, proofOnly);
  await verifyRasterProofFiles(candidate, verified, signal);
  if (prepareOnly) {
    const prepared = await retainRasterProof(candidate, generatedReal, "prepared");
    console.log(`Prepared Raster release candidate ${candidateManifestSha256} at ${prepared}`);
  } else {
    await runRasterAcceptancePhaseV1(candidate, "startup", signal).catch(async (error: unknown) => {
      console.log("Failed Raster candidate retained at " + await retainRasterProof(candidate, generatedReal, "failed"));
      throw error;
    });
    const proof = await retainRasterProof(candidate, generatedReal, "passed");
    console.log("Runnable Raster proof retained at " + proof + (proofOnly ? "; full release acceptance and Pages staging were not run." : "; full release acceptance continues."));
    await completeRasterStage(proofOnly, {
      clipboard: () => runRasterAcceptancePhaseV1(proof, "clipboard", signal),
      release: async () => {
        await runRasterAcceptancePhaseV1(proof, "release", signal);
        await runRasterAcceptancePhaseV1(proof, "settled", signal);
        await runRasterAcceptancePhaseV1(proof, "devices", signal);
      },
      browser: (engine) => runRasterAcceptancePhaseV1(proof, engine, signal),
      evidence: () => verifyRasterProofFiles(proof, verified, signal),
      publish: async () => {
        assert.equal(createHash("sha256").update(await readFile(join(proof, ".static-site.json"), { signal })).digest("hex"), candidateManifestSha256, "Retained candidate manifest changed after approval");
        assert.ok(provenanceSource, "Release source provenance is required for installed readback");
        const staged = await publishStaticSite({
          ...publication, target: resolve(checkout), baseline, expectedPreviousReceiptSha256,
          verifiedPreview: { scope: "distribution", receipt: verified },
          progress: ({ phase, done, total }) => report(phase, done, total),
        });
        assert.deepEqual(staged, verified);
        const verifier = fileURLToPath(new URL("./verify-installed-raster-pages.py", import.meta.url));
        const readback = await promisify(execFile)("repo", [
          "tools", "exec", "--light", "python", "--", verifier, resolve(checkout),
          "--candidate-manifest-sha256", candidateManifestSha256, "--component-source", provenanceSource, "--wasm", materials.componentSha256,
        ], { signal });
        process.stdout.write(readback.stdout);
        console.log(`Staged the verified ${site.host} release with ${staged.files.length} files in ${resolve(checkout)}`);
      },
    });
  }
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
  await rm(work, { recursive: true, force: true });
}
