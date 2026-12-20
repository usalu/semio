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

const manifest = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🥪️shell-tests-docs-2/📦️packages/🦀️rust/Cargo.toml";
const selectors = cargoProfileSelectorsV1(workspace, resolve(workspace, manifest), "prototype", "test")
  .filter(selector => !selector.startsWith("profile.prototype.inherits="))
  .map(selector => selector.replace(/^profile\.prototype\./u, "profile.test."));
const output = join(import.meta.dirname, "🗑️generated", "native-wgpu-folders");
await mkdir(output, { recursive: true });
cancellation.signal.throwIfAborted();
child = Bun.spawn(["repo", "cargo", "--store=isolated", "--configuration=prototype", "--", "test", "-j", "1", "--locked", "--manifest-path", manifest,
  "-p", "semio-renderer-wgpu-shell-tests-docs-2", "--lib", ...selectors.flatMap(selector => ["--config", selector]), "local_folders_tests::", "--", "--test-threads=1"], {
  cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit",
  env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1", SEMIO_TEST_ARTIFACT_DIR: output },
});
const verdict = await child.exited;
console.log(`WGPU folder laws exited ${verdict}`);
process.exitCode = verdict;
