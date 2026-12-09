import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { ownedRowsV1, terminateOwnedProcessTree } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";

export function argumentsV1(args: string[]) {
  assert.equal(args.length, 4, "Provide --binary <absolute path> --sha256 <verified digest>");
  assert.equal(args[0], "--binary");
  assert.ok(isAbsolute(args[1]!), "The published binary path must be absolute");
  assert.equal(args[2], "--sha256");
  assert.match(args[3]!, /^[a-f0-9]{64}$/u);
  return { binary: args[1]!, digest: args[3]! };
}

export function producerRunsV1(output: string): number {
  return [...output.matchAll(/Generated source producer ["']?ui-contract["']? runs:/gu)].length;
}

export async function main(args: string[]) {
  const { binary, digest } = argumentsV1(args);
  const sha = async () => createHash("sha256").update(await readFile(binary)).digest("hex");
  assert.equal(await sha(), digest, "Published launcher digest differs");
  assert.notEqual(process.platform, "win32", "This bounded smoke requires process-table accounting; use a supported host with it");
  const output = join(import.meta.dirname, "🗑️generated");
  await mkdir(output, { recursive: true });
  const log = join(output, `producer-smoke-${Date.now()}.log`);
  const env = { ...process.env, SEMIO_REPO_BINARY: binary, PATH: dirname(binary) + ":" + (process.env.PATH ?? "") };
  delete env.SEMIO_TASK_PROJECT;
  delete env.SEMIO_GENERATED_SOURCE_ANCESTRY;
  const child = spawn(binary, ["cargo", "--store=isolated", "--configuration=prototype", "--parallelism=1", "--", "test", "-p", "semio-ui-contract-typegen", "--test", "typegen_export"], { cwd: process.cwd(), env, detached: true, stdio: ["ignore", "pipe", "pipe"] });
  let body = "", failure: string | undefined, peak = 0;
  const stop = (why: string) => { if (failure) return; failure = why; if (child.pid) terminateOwnedProcessTree(child.pid); };
  const interrupt = () => stop("cancelled");
  process.once("SIGINT", interrupt); process.once("SIGTERM", interrupt);
  const capture = (chunk: Buffer) => {
    body += chunk.toString("utf8");
    if (Buffer.byteLength(body) > 4 * 1024 * 1024) stop("output exceeded 4 MiB");
    if (producerRunsV1(body) > 1) stop("ui-contract producer repeated");
  };
  child.stdout.on("data", capture); child.stderr.on("data", capture);
  const timer = setTimeout(() => stop("exceeded 120 seconds"), 120000);
  const monitor = setInterval(() => {
    if (!child.pid) return;
    const rows = ownedRowsV1(child.pid);
    if (!rows) return stop("process table unavailable");
    peak = Math.max(peak, rows.length);
    if (rows.length > 24) stop("owned tree exceeded 24 processes");
  }, 500);
  try {
    const result = await new Promise<{ status: number | null; signal: string | null }>((resolve, reject) => { child.once("error", reject); child.once("close", (status, signal) => resolve({ status, signal })); });
    await writeFile(log, body);
    assert.equal(failure, undefined, failure);
    assert.deepEqual(result, { status: 0, signal: null }, "Smoke process failed");
    assert.equal(producerRunsV1(body), 1, "Expected one visible ui-contract scheduling notice; zero is inconclusive");
    assert.equal(await sha(), digest, "Published launcher changed during smoke");
    console.log(JSON.stringify({ result, visibleProducerSchedules: 1, peakProcesses: peak, log }));
  } finally { clearTimeout(timer); clearInterval(monitor); process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", interrupt); if (child.pid && child.exitCode === null && child.signalCode === null) terminateOwnedProcessTree(child.pid); }
}

if (import.meta.main) main(process.argv.slice(2)).catch(error => { console.error(error); process.exitCode = 1; });
