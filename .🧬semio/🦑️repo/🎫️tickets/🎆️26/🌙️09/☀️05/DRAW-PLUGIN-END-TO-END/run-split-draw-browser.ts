/** 🌐️ Runs the receipt-pinned Draw browser checks against one already verified local server. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";

const [origin, staged, pin, attempt] = Bun.argv.slice(2);
assert(origin && staged && /^[a-f0-9]{64}$/.test(pin ?? "") && /^[a-z0-9-]+$/.test(attempt ?? ""));
const runner = join(import.meta.dir, "run-fresh-draw-browser.ts");
const generated = join(import.meta.dir, "🗑️generated", "performance-dec10");
let workload: ReturnType<typeof Bun.spawn> | undefined;
const stop = () => workload?.kill("SIGTERM");
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
let status = 0;
try {
  for (const [locale, name, scenario] of [
    ["en", attempt!, "draw-end-to-end"],
    ["de", attempt! + "-de", "draw-locale-smoke"],
  ]) {
    workload = Bun.spawn([
      "repo", "tools", "exec", "--light", "bun", "--",
      runner, origin, resolve(staged), pin!, locale!, name!, scenario!,
    ], {
      env: {
        ...process.env,
        DRAW_FRESH_EXISTING_HOST: "1",
        DRAW_REPEAT_TRACE: "1",
        DRAW_REQUIRE_SVG11_XLINK: "1",
      },
      stdin: "ignore", stdout: "inherit", stderr: "inherit",
    });
    const result = await workload.exited;
    workload = undefined;
    if (status === 0) status = result;
    const report = await Bun.file(join(generated, "fresh-report-" + name! + ".json")).json();
    assert(report.verifiedBeforeAndAfter && report.component === pin && report.locale === locale);
  }
  process.exitCode = status;
} finally {
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
