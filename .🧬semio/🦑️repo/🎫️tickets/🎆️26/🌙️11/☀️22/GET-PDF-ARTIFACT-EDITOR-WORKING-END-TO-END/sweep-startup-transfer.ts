import type { Browser } from "playwright";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { startupRequestDetail } from "./startup-request-detail.mjs";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { fixture, out, runSteps, session, verdicts } from "./journey-kit.ts";
import { collectStartupTransfer } from "./startup-transfer-browser.ts";
import { splitStartupWitness } from "./split-startup-witness.mjs";

if (!process.env.PDF_PANE_URL || !process.env.PDF_JOURNEY_OUT || (process.env.PDF_JOURNEY_ENGINE ?? "chromium") !== "chromium") {
  throw new Error("Provide an isolated static site URL, a separate journey output name, and Chromium");
}

const origin = new URL(process.env.PDF_PANE_URL);
const evidencePath = relative(resolve(import.meta.dir, "🗑️generated"), out);
if (origin.protocol !== "http:" || origin.hostname !== "127.0.0.1" || !evidencePath || isAbsolute(evidencePath) || evidencePath === ".." || evidencePath.startsWith(".." + sep)) {
  throw new Error("Use a loopback release server and a separate ticket-generated output directory");
}

async function startup(browser: Browser) {
  let capture: Awaited<ReturnType<typeof collectStartupTransfer>> | undefined;
  const start = performance.now();
  const pane = await session(browser, "en-US", "startup-transfer", undefined, {
    consoleLimitBytes: 1_000_000,
    storageEvidence: false,
    observeCores: async (context, page, url) => {
      capture = await collectStartupTransfer(context, page, url);
      return async () => capture?.stop();
    },
  });
  const result: Record<string, unknown> = {};
  try {
    const boot = capture!.mark();
    result.bootMs = Math.round(performance.now() - start);
    result.boot = boot;
    result.bootDetail = startupRequestDetail(boot);
    const bytes = await readFile(fixture);
    result.fixture = { bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
    const opened = await pane.open(fixture);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    const end = capture!.mark();
    result.openedMs = Math.round(performance.now() - start);
    result.opened = end;
    result.openedDetail = startupRequestDetail(end);
    result.faults = pane.faults.slice(0, 12);
    const splitOwner = splitStartupWitness(end);
    result.splitOwner = splitOwner;
    if (!splitOwner.pass) throw new Error("Split owner startup witness failed");
    if (end.dropped || end.errors.length || end.workerLanes === 0 || end.totals.workerWireBytes === 0) throw new Error("Incomplete page and worker transfer capture");
    if (pane.faults.length) throw new Error("Browser console errors during startup or open");
    verdicts.push({ step: "Cold startup and first PDF open recorded", pass: true, evidence: result });
  } catch (error) {
    verdicts.push({ step: "Cold startup and first PDF open recorded", pass: false, evidence: { ...result, error: String(error) } });
  } finally {
    try { await pane.verifyOfficialEditor?.(); }
    finally { await pane.close(); }
  }
}

await runSteps(["startup"], { startup });
