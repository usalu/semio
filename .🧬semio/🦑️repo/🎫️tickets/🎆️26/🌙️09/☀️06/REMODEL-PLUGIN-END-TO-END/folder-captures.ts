/** 🧪 Runs the captured saved-folder restore matrix against one explicitly identified release core. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { join } from "node:path";
import captures from "./folder-captures.json";

const { SEMIO_FOLDER_CANDIDATE_DIR, SEMIO_FOLDER_MATERIALIZED_MODULES, SEMIO_FOLDER_CANDIDATE_SHA256 } = process.env;
if (Boolean(SEMIO_FOLDER_CANDIDATE_DIR) === Boolean(SEMIO_FOLDER_MATERIALIZED_MODULES) || !/^[0-9a-f]{64}$/u.test(SEMIO_FOLDER_CANDIDATE_SHA256 ?? "")) {
  throw Error("supply exactly one browser materialization and its expected SHA-256");
}
const requested = process.argv.slice(2);
if (requested.some(id => !captures.some(capture => capture.id === id))) throw Error("unknown capture");
const cases = requested.length ? captures.filter(capture => requested.includes(capture.id)) : captures;
const generated = join(import.meta.dir, "🗑️generated", "release-1226");
const reports = process.env.SEMIO_FOLDER_CAPTURES_REPORT_ROOT ?? join(generated, "mounted-captures", SEMIO_FOLDER_CANDIDATE_SHA256!.slice(0, 12));

for (const capture of cases) {
  const archive = join(generated, capture.archive);
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(archive)) { hash.update(chunk); bytes += chunk.length; }
  if (bytes !== capture.bytes || hash.digest("hex") !== capture.sha256) throw Error(`capture identity mismatch for ${capture.id}`);
  const reportDir = join(reports, capture.id);
  const status = await Bun.spawn([process.execPath, join(import.meta.dir, "folder-guest-probe.ts")], {
    env: { ...process.env, SEMIO_FOLDER_REPORT_DIR: reportDir, SEMIO_FOLDER_FRONTIER_ARCHIVE: archive, SEMIO_FOLDER_FRONTIER_DOCUMENT: capture.document, SEMIO_FOLDER_EXPECT_FRONTIER_READY: "1" },
    stdout: "inherit",
    stderr: "inherit",
  }).exited;
  if (status !== 0) process.exitCode = 1;
}
