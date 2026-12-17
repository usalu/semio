/** 🚦️ Runs the Draw browser acceptance only after the queued build publishes a new owned component. */
import assert from "node:assert/strict";
import { basename, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [buildLog, buildPidArgument, baseline, directoryArgument, detailLog, heldRoot, heldDigest] = Bun.argv.slice(2);
const buildPid = Number(buildPidArgument);
assert(buildLog && Number.isSafeInteger(buildPid) && buildPid > 1 && /^[a-f0-9]{64}$/u.test(baseline ?? "") && directoryArgument);
const directory = resolve(directoryArgument);
assert(heldRoot === undefined ? heldDigest === undefined : /^[a-f0-9]{64}$/u.test(heldDigest ?? ""));
const buildAlive = () => {
  try { process.kill(buildPid, 0); return true; }
  catch (error) { if ((error as NodeJS.ErrnoException).code === "ESRCH") return false; throw error; }
};
let report: string | undefined;
const cutoff = Date.now() + 6 * 60 * 60 * 1000;
while (Date.now() < cutoff) {
  const log = Bun.file(buildLog);
  const beginning = await log.slice(0, 2048).text();
  const run = beginning.match(/^Run ([^ :]+):/mu)?.[1];
  const tail = await log.slice(Math.max(0, log.size - 65536)).text();
  const completed = run === undefined ? undefined : tail.split("\n").find(line => line.startsWith("Run " + run + " ended with exit code "));
  if (completed) {
    assert.match(completed, /ended with exit code 0:/u, "Draw component build failed");
    const details = detailLog ? Bun.file(detailLog) : undefined;
    const output = details ? await details.slice(Math.max(0, details.size - 65536)).text() : tail;
    report = output.match(/^(?:Iterated draw; report |\[component\] semio:draw: built, described and materialized; report )(.+)$/mu)?.[1]?.trim();
    assert(report, "The successful component build produced no iteration report");
    break;
  }
  assert(buildAlive(), "The component command exited without a build receipt");
  await delay(5000);
}
assert(report, "The component completion exceeded the observation deadline");
const published = await Bun.file(join(directory, "🧾️receipt.json")).json() as { pluginId?: string; profile?: string; wasmSha256?: string };
assert.equal(published.pluginId, "draw");
assert.equal(published.profile, "prototype");
assert.match(published.wasmSha256 ?? "", /^[a-f0-9]{64}$/u);
assert.notEqual(published.wasmSha256, baseline, "The build left the earlier Draw component in place");
if (heldRoot) {
  const verifier = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
    join(import.meta.dir, "verify-draw-held-publication.ts"), directory, heldRoot, heldDigest!, published.wasmSha256!],
  { stdout: "inherit", stderr: "inherit", stdin: "ignore" });
  assert.equal(await verifier.exited, 0, "The publication must match the held Draw build before acceptance");
}
console.log(JSON.stringify({ component: published.wasmSha256, report, directory: basename(directory), heldDigest }));
let child: ReturnType<typeof Bun.spawn> | undefined;
let stopped = false;
const stop = () => { stopped = true; if (child?.exitCode === null) child.kill("SIGTERM"); };
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  for (const [locale, scenario, port] of [["en", "draw-end-to-end", "6083"], ["de", "draw-locale-smoke", "6084"]] as const) {
    if (stopped) break;
    const runner = join(import.meta.dir, "run-fresh-draw-browser.ts");
    child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", runner,
      "http://127.0.0.1:" + port, directory, published.wasmSha256!, locale, "local-candidate-" + locale, scenario], {
      env: { ...process.env, DRAW_VERIFY_RASTER_SCOPE_REPLACE: "1", DRAW_VERIFY_RASTER_WARM_CACHE: "1",
        ...(heldRoot ? { DRAW_BROWSER_HELD_ROOT: heldRoot } : {}) },
      stdout: "inherit", stderr: "inherit", stdin: "ignore",
    });
    const status = await child.exited;
    if (status !== 0 && !process.exitCode) process.exitCode = status;
  }
} finally {
  stop();
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);
}
