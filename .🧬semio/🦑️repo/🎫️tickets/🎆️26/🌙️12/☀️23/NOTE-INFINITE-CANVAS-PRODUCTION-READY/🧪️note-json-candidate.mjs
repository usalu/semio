/** 📖️ Verify paged Note JSON opening and cancellation against one sealed candidate. */
import { requireCandidateRelease } from "./📦️candidate-release.mjs";
import { journey, servedSiteIdentity } from "./🐍️journey-lib.mjs";
import { noteJsonDelivery } from "./🐍️note-json-delivery.mjs";

const rawUrl = process.env.SEMIO_PROBE_URL;
const artifact = process.env.NOTE_CANDIDATE_ARTIFACT;
await requireCandidateRelease(rawUrl, artifact, servedSiteIdentity);
const url = new URL(rawUrl).href;
const failed = [];

for (const name of ["note-json-paged", "note-json-paged-cancel"]) {
  const scenario = noteJsonDelivery[name];
  const report = await journey(name, scenario.run, scenario.options);
  await requireCandidateRelease(url, artifact, servedSiteIdentity);
  if (report.artifact !== artifact || report.url !== url) throw Error(`${name} observed a different candidate.`);
  if (report.failed || !report.passed || report.faults.length) failed.push(name);
}
if (failed.length) throw Error(`Candidate checks failed for ${failed.join(", ")}.`);
