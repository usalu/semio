import assert from "node:assert/strict";
import { closeSync, openSync, renameSync } from "node:fs";
import { fileURLToPath } from "node:url";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const log = fileURLToPath(new URL("🗑️generated/descriptors-capacity-retry.log", import.meta.url));
if (await Bun.file(log).exists()) {
  const prior = new URL("🗑️generated/descriptors-capacity-" + Date.now() + ".log", import.meta.url);
  renameSync(log, fileURLToPath(prior));
}
const fd = openSync(log, "wx");
const command = ["repo", "components", "describe", ...roster.owners.map(owner => owner.id), "--profile", "prototype", "--snapshot-sources", "--language=en"];
const publisher = (() => {
  try {
    return Bun.spawn(command, { cwd: workspace, stdin: "ignore", stdout: fd, stderr: fd });
  } finally { closeSync(fd); }
})();
console.log("Started exact descriptor publisher PID " + publisher.pid);
const followerPath = fileURLToPath(new URL("follow-descriptor-capacity-retry.ts", import.meta.url));
let follower: ReturnType<typeof Bun.spawn> | undefined;
try {
  const published = await publisher.exited;
  console.log("Descriptor publisher exited " + published);
  assert.equal(published, 0, "Descriptor publication must finish successfully");
  follower = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", followerPath], {
    cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  const verified = await follower.exited;
  console.log("Ordered release follower exited " + verified);
  assert.equal(verified, 0, "Release verification must finish successfully");
} finally {
  if (publisher.exitCode === null) publisher.kill();
  if (follower?.exitCode === null) follower.kill();
}
