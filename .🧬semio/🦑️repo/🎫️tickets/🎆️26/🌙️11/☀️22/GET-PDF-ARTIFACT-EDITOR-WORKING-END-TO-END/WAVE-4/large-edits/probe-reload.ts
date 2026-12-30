import type { Browser } from "playwright";
import { join } from "node:path";
import { fixtures, runSteps, session, verdicts } from "../../journey-kit.ts";

/** 🔁️ An edit followed by a reload at once: the browser asks, the person stays, the edit is there. An edit, ten seconds,
 * a reload: the browser does not ask and the edit is there after it.
 * Usage: `PDF_PANE_URL=<site> sh run-one.sh reload-guard WAVE-4/large-edits/probe-reload` */
async function guard(browser: Browser) {
  const pane = await session(browser, "en-US", "reload-guard");
  const asked: string[] = [], evidence: Record<string, unknown> = {};
  pane.page.on("dialog", dialog => { asked.push(dialog.type()); void dialog.dismiss().catch(() => undefined); });
  const marker = () => pane.page.evaluate(() => document.querySelector("[data-semio-unsaved-marker]") !== null);
  const insert = async (value: string, reloadAtOnce: boolean) => {
    await pane.press("insert-text");
    for (const [key, entry] of Object.entries({ page: "1", x: "72", y: "700", text: value, height: "14" })) await (await pane.field("insert-text", key)).fill(entry);
    await pane.submit("insert-text");
    if (reloadAtOnce) await pane.page.evaluate(() => { setTimeout(() => location.reload(), 0); });
  };
  try {
    const opened = await pane.open(join(fixtures, "batch2", "tools.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(3000);
    await pane.showTab("pdf.object");
    await insert("STAYED HERE", true);
    await pane.page.waitForTimeout(4000);
    evidence.askedAtOnce = asked.length;
    evidence.shownAfterStay = await pane.shows("STAYED HERE", 30_000);
    await pane.page.waitForTimeout(10_000);
    evidence.markerAfterTenSeconds = await marker();
    await pane.showTab("pdf.object");
    await insert("LATER ONE", false);
    await pane.shows("LATER ONE", 30_000);
    await pane.page.waitForTimeout(10_000);
    const before = asked.length;
    await pane.page.evaluate(() => { setTimeout(() => location.reload(), 0); });
    await pane.page.waitForTimeout(25_000);
    evidence.askedAfterWaiting = asked.length - before;
    evidence.stayedTextAfterReload = await pane.shows("STAYED HERE", 30_000);
    evidence.laterTextAfterReload = await pane.shows("LATER ONE", 30_000);
    await pane.shot("after-reload");
  } catch (error) {
    evidence.error = String(error).slice(0, 400);
    await pane.shot("reload-failed").catch(() => undefined);
  } finally {
    console.log(`TIMING reload-guard ${JSON.stringify(evidence)}`);
    verdicts.push({ step: "reload at once asks and keeps the edit; reload after waiting does not ask", pass: (evidence.askedAtOnce as number) >= 1 && evidence.shownAfterStay === true && evidence.askedAfterWaiting === 0 && evidence.laterTextAfterReload === true, evidence });
    await pane.context.close();
  }
}

await runSteps(["guard"], { guard });
