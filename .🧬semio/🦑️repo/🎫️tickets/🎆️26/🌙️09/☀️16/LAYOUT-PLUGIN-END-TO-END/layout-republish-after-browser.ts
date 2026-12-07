/** ⏳ Publishes a new sealed Layout generation after the prior browser listener releases its lease. */
import assert from "node:assert/strict";
import { closeSync, openSync, readFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const [prior, output] = process.argv.slice(2);
const idPattern = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/;
assert.match(prior ?? "", idPattern);
assert.match(output ?? "", /^[a-z0-9-]{1,28}$/);
const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
assert.ok(repo === "repo" || isAbsolute(repo), "Use the installed repo executable");
const buildLog = output + "-build.log";
const priorReceipt = join(root, ".cache", "f", "runs", prior, "run.json");
const started = performance.now();
let active;
let signalExit;
const interrupt = () => { signalExit = 130; active?.kill("SIGINT"); };
const terminate = () => { signalExit = 143; active?.kill("SIGTERM"); };
process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);

try {
  while (signalExit === undefined) {
    const receipt = JSON.parse(readFileSync(priorReceipt, "utf8"));
    assert.equal(receipt.id, prior);
    assert.ok(receipt.command.includes("layout-browser-after-build.ts"), "Wait for the previous publication browser plan");
    if (receipt.state === "finished") break;
    assert.equal(receipt.state, "running");
    assert.ok(performance.now() - started < 4 * 60 * 60 * 1000, "Previous browser plan did not finish in four hours");
    await Bun.sleep(2000);
  }
  if (signalExit !== undefined) process.exit(signalExit);

  const log = openSync(join(generated, buildLog), "wx");
  try {
    active = Bun.spawn([repo, "capacity", "run", "--memory=4096", "--cpu=3", "--", repo, "./📜️script.ts",
      "components", "describe", "layout", "--profile", "prototype", "--facet", "browser", "--snapshot-sources"],
      { cwd: root, env: process.env, stdout: log, stderr: log });
  } finally {
    closeSync(log);
  }
  const buildExit = await active.exited;
  if (signalExit !== undefined) process.exit(signalExit);
  if (buildExit !== 0) {
    console.error("Layout publication failed. See " + buildLog);
    process.exit(buildExit || 1);
  }
  const completed = readFileSync(join(generated, buildLog), "utf8");
  const run = completed.match(/^Run (\S+):/);
  const cut = completed.match(/^\[snapshot\] source root (.+) digest [a-f0-9]{64}$/m);
  assert.match(run?.[1] ?? "", idPattern);
  assert.ok(cut, "The publication must record its first sealed source cut");
  active = Bun.spawn([repo, "tools", "exec", "--light", "bun", "--",
    "./" + relative(root, join(ticket, "layout-browser-after-build.ts")), run![1], cut[1], output, buildLog],
    { cwd: root, env: { ...process.env, SEMIO_JOURNEY_AFTER_RUN: undefined, SEMIO_JOURNEY_RETRY_REPORT_BASE: undefined }, stdout: "inherit", stderr: "inherit" });
  process.exitCode = signalExit ?? await active.exited;
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", terminate);
}
