import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { cargoProfileSelectorsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts";

const cadLaws = process.argv[2];
if (cadLaws !== "--now" && (!cadLaws || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(cadLaws))) throw Error("The focused CAD law run is required");
const workspace = process.cwd();
const record = cadLaws === "--now" ? undefined : join(workspace, ".cache", "f", "runs", cadLaws, "run.json");
const cancellation = new AbortController();
let child: ReturnType<typeof Bun.spawn> | undefined;
const stop = () => {
  cancellation.abort();
  child?.kill();
};
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

if (record) {
  console.log("Waiting for the CAD native laws before running the WGPU folder fixture.");
  while (true) {
    cancellation.signal.throwIfAborted();
    const run = await Bun.file(record).json();
    if (run.state !== "running") {
      if (run.exitCode !== 0) throw Error(`The CAD native laws exited ${run.exitCode}`);
      break;
    }
    await delay(5000, undefined, { signal: cancellation.signal });
  }
}

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
const suites = [
  ["🥪️shell-tests-docs-2", "semio-renderer-wgpu-shell-tests-docs-2", "local_folders_tests::"],
  ["🪝️shell-window-actions", "semio-renderer-wgpu-shell-window-actions", "cancellation_during_pending_publish_keeps_custody_until_submitted"],
] as const;
const output = join(import.meta.dirname, "🗑️generated", "native-wgpu-folders");
await mkdir(output, { recursive: true });
let verdict = 0;
for (const [directory, packageName, filter] of suites) {
  cancellation.signal.throwIfAborted();
  const manifest = join(root, directory, "📦️packages", "🦀️rust", "Cargo.toml");
  const selectors = cargoProfileSelectorsV1(workspace, resolve(workspace, manifest), "prototype", "test")
    .filter(selector => !selector.startsWith("profile.prototype.inherits="))
    .map(selector => selector.replace(/^profile\.prototype\./u, "profile.test."));
  child = Bun.spawn(["repo", "cargo", "--store=isolated", "--configuration=prototype", "--", "test", "-j", "1", "--locked", "--manifest-path", manifest,
    "-p", packageName, "--lib", ...selectors.flatMap(selector => ["--config", selector]), filter, "--", "--test-threads=1"], {
    cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit",
    env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1", SEMIO_TEST_ARTIFACT_DIR: output },
  });
  const result = await child.exited;
  child = undefined;
  console.log(`WGPU ${filter} exited ${result}`);
  verdict ||= result;
}
console.log(`WGPU folder laws exited ${verdict}`);
process.exitCode = verdict;
