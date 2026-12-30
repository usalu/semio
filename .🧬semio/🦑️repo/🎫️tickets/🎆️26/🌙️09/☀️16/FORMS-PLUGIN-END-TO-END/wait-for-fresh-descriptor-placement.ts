/** 🛰️ Waits for the repository's validated live cut before one alternate release-tool request. */
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";

const {readReplicaCutV1, replicaCutRefusalV1} = await import(pathToFileURL(resolve(
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts",
)).href);
const [ownerId, seconds, ...extra] = process.argv.slice(2);
if (!ownerId || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(ownerId) ||
    !seconds || !/^\d+$/u.test(seconds) || Number(seconds) < 1 || Number(seconds) > 1800 || extra.length) {
  throw Error("Provide the live release descriptor run ID and a wait budget of 1–1800 seconds");
}
const root = process.cwd();
const refusal = replicaCutRefusalV1();
if (refusal) throw Error(refusal.en);
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
const expires = Date.now() + Number(seconds) * 1000;
const receiptPath = resolve(root, ".cache/f/runs", ownerId, "run.json");
const publication = resolve(root, ".cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/.semio-artifact.json");
try {
  while (Date.now() < expires) {
    stop.signal.throwIfAborted();
    const owner = JSON.parse(readFileSync(receiptPath, "utf8")) as {id?: string; state?: string};
    if (owner.id !== ownerId || owner.state !== "running" || existsSync(publication)) {
      console.log("The local descriptor run changed or a release artifact appeared");
      process.exitCode = 0;
      break;
    }
    const now = Date.now();
    if (readReplicaCutV1(root, now) && readReplicaCutV1(root, now + 15_000)) {
      console.log("Verified fresh repository cut. Placing one Darwin release-tool request.");
      const child = Bun.spawn([
        "repo", "fleet", "run", "--on", "any", "--platform=darwin-arm64", "--headroom=4096", "--seconds=3600",
        "run", "@semio-tech/os-plugin-describe-rs:release-tool", "--configuration=release",
      ], {cwd:root, env:{...process.env, SEMIO_FLEET_STORE_ROOT:"/Volumes/semio-store"}, stdin:"ignore", stdout:"inherit", stderr:"inherit"});
      const cancel = () => child.kill("SIGINT");
      stop.signal.addEventListener("abort", cancel, {once:true});
      try { process.exitCode = await child.exited; }
      finally { stop.signal.removeEventListener("abort", cancel); }
      break;
    }
    await sleep(1000, undefined, {signal:stop.signal});
  }
  if (process.exitCode === undefined) {
    console.log("No fresh repository cut within the watch budget");
    process.exitCode = 2;
  }
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
