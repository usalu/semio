import { chromium, session, fixture, runSteps, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";

/** 🔬️ Probe: opens the two-page fixture and records crash, close and disconnect events with timestamps. */
async function probe(browser: Browser) {
  const t0 = Date.now();
  const log = (message: string) => console.log(`+${Date.now() - t0}ms ${message}`);
  browser.on("disconnected", () => log("browser disconnected"));
  const pane = await session(browser, "en-US", "probe-lifecycle");
  pane.page.on("crash", () => log("PAGE CRASH"));
  pane.page.on("close", () => log("page close"));
  pane.context.on("close", () => log("context close"));
  try {
    log("session ready");
    const opened = await pane.open(fixture);
    log(`opened ${JSON.stringify(opened)}`);
    await pane.page.waitForTimeout(3000);
    log("alive after 3 s");
    const acted = await pane.act("go-to-page", { page: process.env.PROBE_PAGE ?? "0" });
    log(`acted ${JSON.stringify(acted).slice(0, 300)}`);
    await pane.page.waitForTimeout(5000);
    log("alive after act");
    verdicts.push({ step: "probe-lifecycle", pass: true, evidence: {} });
  } catch (error) { log(`ERROR ${String(error).slice(0, 600)}`); } finally { await pane.context.close().catch(error => log(`close ${String(error).slice(0, 100)}`)); }
}
await runSteps(["probe"], { probe });
