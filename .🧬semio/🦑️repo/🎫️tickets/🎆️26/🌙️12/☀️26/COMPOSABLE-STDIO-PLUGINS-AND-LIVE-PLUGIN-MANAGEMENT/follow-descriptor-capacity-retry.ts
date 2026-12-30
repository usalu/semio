import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { awaitDescriptorReleaseReceiptV1 } from "./descriptor-launch-observation";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const generated = new URL("🗑️generated/", import.meta.url);
const launchLog = Bun.file(new URL("descriptors-capacity-retry.log", generated));
const followOnName = "follow-on-descriptor-retry.log";
const observation = await awaitDescriptorReleaseReceiptV1(await launchLog.text(), false, async id => {
  const receipt = Bun.file(join(workspace, ".cache", "f", "runs", id, "run.json"));
  try { return await receipt.json(); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
});
assert(observation.state === "completed", "Stdio publisher must supply its final successful managed receipt");
const { run } = observation;
console.log("Verifying completed Stdio descriptor run " + run);

const descriptorLog = Bun.file(new URL(followOnName, generated));
const descriptors = Bun.spawn(["repo", fileURLToPath(new URL("verify-release-publication.ts", import.meta.url)), `--standard-run=${run}`, "--language=en"], {
  cwd: workspace, stdout: descriptorLog, stderr: "inherit",
});
assert.equal(await descriptors.exited, 0, "Descriptor follow-on publication did not finish");

const liveHub = Bun.spawn(["repo", fileURLToPath(new URL("verify-live-hub-after-publication.ts", import.meta.url)), `--standard-run=${run}`, `--follow-on-log=${followOnName}`, "--language=en"], {
  cwd: workspace, stdout: "inherit", stderr: "inherit",
});
assert.equal(await liveHub.exited, 0, "Live Hub verification did not finish");
