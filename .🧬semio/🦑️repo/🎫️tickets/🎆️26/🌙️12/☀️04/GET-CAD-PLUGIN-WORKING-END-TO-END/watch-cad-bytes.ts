import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const browser = process.argv[2];
if (!browser || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(browser)) throw Error("The current CAD prototype run is required");
const workspace = process.cwd();
const runDirectory = join(workspace, ".cache", "f", "runs", browser);
const cancellation = new AbortController();
let child: ReturnType<typeof Bun.spawn> | undefined;
const stop = () => {
  cancellation.abort();
  child?.kill();
};
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

console.log("Waiting for the CAD prototype reservation before starting the byte-return regression.");
while (true) {
  cancellation.signal.throwIfAborted();
  const file = Bun.file(join(runDirectory, "output.log"));
  const text = await file.slice(Math.max(0, file.size - 131072)).text();
  const run = await Bun.file(join(runDirectory, "run.json")).json();
  if (/^CAD ready at /mu.test(text) || run.state !== "running") break;
  await delay(5000, undefined, { signal: cancellation.signal });
}

cancellation.signal.throwIfAborted();
const manifest = "🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/Cargo.toml";
child = Bun.spawn(["repo", "cargo", "--store=isolated", "--configuration=prototype", "--", "test", "-j", "1", "--locked", "--manifest-path", manifest,
  "-p", "semio-framework-job", "--features", "testkit", "--test", "original-page-return", "cancelled_contiguous_append_settles_interrupted_admission_before_backing_release", "--", "--exact"], {
  cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit",
  env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1" },
});
const verdict = await child.exited;
console.log(`Byte-return regression exited ${verdict}`);
process.exitCode = verdict;
