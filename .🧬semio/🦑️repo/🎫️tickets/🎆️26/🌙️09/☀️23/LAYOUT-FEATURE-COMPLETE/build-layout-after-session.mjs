/** 🎛️ Starts the pinned Layout host build after the guest's browser session stages. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const runIdPattern = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;

export function layoutSessionRunStatus(run, sessionRunId, nativeRunId) {
  assert.ok(run.id === sessionRunId && run.command.includes(`stage-layout-after-native.mjs ${nativeRunId} `), "Expected the approved Layout session watcher");
  if (run.state === "running") return false;
  assert.ok(run.state === "finished" || run.state === "failed", "Unexpected Layout session status");
  assert.ok(run.state === "finished" && run.exitCode === 0, `Layout session watcher ${sessionRunId} failed`);
  return true;
}

if (basename(process.argv[1] ?? "") === basename(fileURLToPath(import.meta.url))) {
  const [sessionRunId, nativeRunId, hostCut, ...rest] = process.argv.slice(2);
  assert.ok(runIdPattern.test(sessionRunId ?? "") && runIdPattern.test(nativeRunId ?? "") && /^[a-f0-9]{64}$/u.test(hostCut ?? "") && !rest.length,
    "Pass the approved Layout session run, native run and host cut digest");
  const record = join(process.cwd(), ".cache/f/runs", sessionRunId, "run.json");
  const controller = new AbortController();
  const abort = () => controller.abort();
  process.once("SIGTERM", abort);
  process.once("SIGINT", abort);
  try {
    console.log(`Awaiting Layout session run ${sessionRunId} before building host cut ${hostCut}`);
    while (!layoutSessionRunStatus(JSON.parse(await readFile(record, "utf8")), sessionRunId, nativeRunId)) {
      await delay(15_000, undefined, { signal: controller.signal });
    }
    const script = fileURLToPath(new URL("./stage-layout-catalog.ts", import.meta.url));
    await new Promise((resolve, reject) => {
      const child = spawn("repo", ["tools", "exec", "--light", "--language=en", "bun", "--",
        script, "build-layout-react-release", `--source-cut=${hostCut}`], {
        cwd: process.cwd(), stdio: "inherit", signal: controller.signal,
        env: { ...process.env, SEMIO_OFFLOAD: "never", CARGO_BUILD_JOBS: "1", SEMIO_COMPILER_PARALLELISM: "1" },
      });
      child.once("error", reject);
      child.once("close", (code, signal) =>
        code === 0 ? resolve() : reject(new Error(`Pinned Layout host build ended with ${signal ?? code}`)));
    });
  } finally {
    process.off("SIGTERM", abort);
    process.off("SIGINT", abort);
  }
}
