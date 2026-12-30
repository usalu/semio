/** 🧭️ Run the offline media journey against an explicitly identified local release. */
import { requireCandidateRelease } from "./📦️candidate-release.mjs";
import { journey, servedSiteIdentity } from "./🐍️journey-lib.mjs";
import { offlineAssetRemount } from "./🐍️offline-asset-remount.mjs";

const expected = process.env.NOTE_CANDIDATE_ARTIFACT;
const candidateUrl = process.env.SEMIO_PROBE_URL;
await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);
const report = await journey("offline-asset-candidate", async (page, tools) => {
  if (tools.artifact !== expected) throw Error("The release changed before opening the journey.");
  await offlineAssetRemount(page, tools);
}, { context: { serviceWorkers: "allow" } });
await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);
if (report.failed) process.exitCode = 1;
