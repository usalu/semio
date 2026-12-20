import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { processPidExistsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const runId = process.argv[2];
if (!runId || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId)) throw Error("A managed Cargo run ID is required");

const workspace = process.cwd();
const record = join(workspace, ".cache", "f", "runs", runId, "run.json");
const cancellation = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"] as const) process.once(signal, () => cancellation.abort());

const readRun = async () => JSON.parse(await readFile(record, "utf8")) as { id: string; pid: number; state: string; exitCode?: number };
console.log(`Waiting for managed Rust run ${runId}`);
for (;;) {
  const run = await readRun();
  if (run.id !== runId) throw Error("The managed Cargo run identity changed");
  if (run.state === "finished") {
    if (run.exitCode !== 0) throw Error(`The targeted CAD Rust suite exited with status ${run.exitCode}`);
    break;
  }
  if (!processPidExistsV1(run.pid)) throw Error("The managed Cargo run exited without a terminal result");
  await delay(5000, undefined, { signal: cancellation.signal });
}

console.log("The targeted CAD Rust suite passed. Running the CAD artifact workspace tests.");
const manifest = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml";
const cargo = spawn("repo", ["cargo", "--store=isolated", "--configuration=prototype", "--parallelism=1", "--",
  "test", "--workspace", "--locked", "--manifest-path", manifest], {
  cwd: workspace,
  env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1" },
  stdio: "inherit",
  signal: cancellation.signal,
});
process.exitCode = await new Promise<number>((resolve, reject) => {
  cargo.once("error", reject);
  cargo.once("exit", code => resolve(code ?? 1));
});
