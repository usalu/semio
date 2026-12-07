/** 🔍 Waits on a managed component run receipt and tests its exact source publication. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [id, source, output, buildLog] = process.argv.slice(2);
assert.match(id ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
assert.ok(source && /^[a-z0-9-]{1,28}$/.test(output ?? ""), "provide source cut and fresh browser report base");
const folder = join(root, ".cache", "f", "runs", id);
const receiptPath = join(folder, "run.json");
assert.match(buildLog ?? "", /^[a-z0-9-]+[.]log$/);
const logPath = join(ticket, "🗑️generated", buildLog);
const started = performance.now();

while (true) {
  const receipt = JSON.parse(readFileSync(receiptPath, "utf8"));
  assert.equal(receipt.id, id);
  assert.match(receipt.command, /components describe layout\b.*--facet browser\b/);
  if (receipt.state === "finished") {
    assert.equal(receipt.exitCode, 0, "managed component build failed");
    break;
  }
  assert.equal(receipt.state, "running");
  assert.ok(performance.now() - started < 4 * 60 * 60 * 1000, "timed out waiting for the managed build");
  await Bun.sleep(5000);
}

const rootPattern = /^\[snapshot\] source root (.+) digest [a-f0-9]{64}$/gm;
const log = readFileSync(logPath, "utf8");
assert.ok(log.startsWith("Run " + id + ":"), "log belongs to the selected managed run");
const recorded = [...log.matchAll(rootPattern)].map(match => match[1]);
assert.equal(recorded[0], source, "the managed run must start from the expected source cut");
const selected = recorded.at(-1);
assert.ok(selected, "a successful managed retry must record its final sealed cut");

const predecessor = process.env.SEMIO_JOURNEY_AFTER_RUN;
if (predecessor) {
  assert.match(predecessor, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
  const predecessorReceipt = join(root, ".cache", "f", "runs", predecessor, "run.json");
  while (true) {
    const receipt = JSON.parse(readFileSync(predecessorReceipt, "utf8"));
    assert.equal(receipt.id, predecessor);
    assert.ok(receipt.command.includes("layout-browser-after-build.ts"), "expected an earlier Layout browser queue");
    if (receipt.state === "finished") break;
    assert.equal(receipt.state, "running");
    assert.ok(performance.now() - started < 4 * 60 * 60 * 1000, "timed out waiting for the earlier Layout browser queue");
    await Bun.sleep(5000);
  }
}

const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
const requestedDrivers = process.env.SEMIO_JOURNEY_DRIVERS ?? "editor,editor-windows,viewer-page,viewer-camera,viewer-fidelity,editor-transfer";
const previous = process.env.SEMIO_JOURNEY_RETRY_REPORT_BASE;
const drivers = previous ? await selectRetryDrivers(previous, requestedDrivers) : requestedDrivers;
if (!drivers) {
  console.log("The previous publication run completed every selected browser journey");
  process.exit(0);
}

async function selectRetryDrivers(previous: string, requested: string): Promise<string> {
  assert.match(previous, /^[a-z0-9-]{1,28}$/);
  const retry: string[] = [];
  for (const driver of requested.split(",")) {
    assert.match(driver, /^[a-z0-9-]+$/);
    const report = await Bun.file(join(ticket, "🗑️generated", previous + "-" + driver, "report.json")).json().catch(() => undefined);
    if (report?.complete !== true) retry.push(driver);
  }
  console.log("Browser journeys to retry: " + retry.join(","));
  return retry.join(",");
}

let active;
const stop = () => active?.kill();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
async function run(file, args, env = process.env) {
  active = Bun.spawn([repo, "tools", "exec", "--light", "bun", "--", relative(root, join(ticket, file)), ...args], {
    cwd: root,
    env,
    stdout: "inherit",
    stderr: "inherit",
  });
  return active.exited;
}
try {
  for (const stage of ["source-boundary", "cancellation", "integration-edges", "rust-edition"]) {
    assert.equal(await run("layout-" + stage + "-preflight.ts", [selected]), 0, stage + " preflight");
  }
  process.exitCode = await run("layout-published-browser.mjs", [selected, "current", output], {
    ...process.env, SEMIO_LAYOUT_REPO: repo, SEMIO_JOURNEY_DRIVERS: drivers,
  });
} finally {
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);
}
