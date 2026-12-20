import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { cargoProfileSelectorsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts";

const check = process.argv[2];
if (check !== "--now" && (!check || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(check))) throw Error("The focused locked CAD check run is required");
const workspace = process.cwd();
const record = check === "--now" ? undefined : join(workspace, ".cache", "f", "runs", check, "run.json");
const abort = new AbortController();
let child: ReturnType<typeof Bun.spawn> | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => { abort.abort(); child?.kill(signal); });
}

if (record) {
  console.log("Waiting for the focused CAD Rust check before running its native laws.");
  for (;;) {
    const run = await Bun.file(record).json();
    if (run.state !== "running") {
      if (run.exitCode !== 0) throw Error(`The focused CAD check ended with ${run.state}`);
      break;
    }
    await delay(5000, undefined, { signal: abort.signal });
  }
}

const manifest = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml";
const mode = "prototype";
const selectors = cargoProfileSelectorsV1(workspace, resolve(workspace, manifest), mode, "test")
  .filter(selector => !selector.startsWith("profile.prototype.inherits="))
  .map(selector => selector.replace(/^profile\.prototype\./u, "profile.test."));
const output = join(import.meta.dirname, "🗑️generated", "native-cad-laws");
await mkdir(output, { recursive: true });
const tests = [
  ["-p", "semio-s-artifact-cad-cad-spatial-archive", "--lib"],
  ["-p", "semio-s-artifact-cad-cad-model", "--test", "cad_model_laws"],
];
const verdicts: number[] = [];
for (const selection of tests) {
  abort.signal.throwIfAborted();
  child = Bun.spawn(["repo", "cargo", "--store=isolated", `--configuration=${mode}`, "--", "test", "-j", "1", "--locked", "--no-fail-fast", ...selection, ...selectors.flatMap(selector => ["--config", selector]), "--manifest-path", manifest], {
    cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit",
    env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1", SEMIO_TEST_ARTIFACT_DIR: output },
  });
  const result = await child.exited;
  verdicts.push(result);
  console.log(`CAD native law ${selection[1]} exited ${result}`);
}
process.exitCode = verdicts.find(code => code !== 0) ?? 0;
