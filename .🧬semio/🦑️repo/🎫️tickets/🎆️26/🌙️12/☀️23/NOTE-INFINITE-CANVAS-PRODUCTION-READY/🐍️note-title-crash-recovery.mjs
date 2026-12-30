/** 🧪️ Exercises explicit title recovery after a page-only renderer crash. */
import { pathToFileURL } from "node:url";
import { deselect, focusCanvas, journey, mod, openInspector, persisted, ready, scene, settled } from "./🐍️journey-lib.mjs";

export async function noteTitleCrashRecovery(page, tools) {
  const { check, context, open, expect: expectFault } = tools;
  await openInspector(page); await deselect(page);
  const before = await persisted(page);
  const title = page.getByRole("textbox", { name: /Note title|Notiztitel/ }).first();
  await title.fill("Before crash");
  await title.press("Enter");
  await settled(page);
  const saved = await persisted(page, before.digest);
  check("published title reached device storage", saved.digest !== before.digest);
  const live = await open();
  await openInspector(live); await deselect(live);
  check("second tab opened the same title", (await scene(live)).document.title === "Before crash");
  await page.bringToFront();
  await page.evaluate(() => { const original = window.setTimeout.bind(window); Object.defineProperty(window, "setTimeout", { configurable: true, value: (handler, delay, ...args) => original(handler, delay === 1500 ? 60000 : delay, ...args) }); });
  await title.fill("Unsubmitted after crash");
  await page.waitForFunction(() => Object.keys(localStorage).some(key => key.startsWith("semio.durable-text-draft.v1:") && localStorage.getItem(key)?.includes("Unsubmitted after crash")), undefined, { timeout: 10000 });
  check("draft was not committed", (await scene(page)).document.title === "Before crash");
  await live.reload({ waitUntil: "domcontentloaded" });
  await ready(live);
  await openInspector(live); await deselect(live);
  check("live author's draft is not offered", await live.getByRole("button", { name: /Restore draft|Entwurf wiederherstellen/i }).count() === 0);
  await live.close();
  await page.evaluate(() => { location.hash = "note-title-expected-crash"; });
  expectFault(/ crash .*#note-title-expected-crash$/);
  const cdp = await context.newCDPSession(page);
  const crashed = page.waitForEvent("crash", { timeout: 10000 });
  void cdp.send("Page.crash").catch(() => {});
  await crashed;
  check("the intended page crashed", true);
  const reopened = await open();
  await openInspector(reopened); await deselect(reopened);
  const restored = reopened.getByRole("textbox", { name: /Note title|Notiztitel/ }).first();
  const offer = reopened.getByRole("button", { name: /Restore draft|Entwurf wiederherstellen/i }).first();
  await offer.waitFor({ timeout: 30000 });
  await offer.click();
  check("explicit choice stages the draft", await restored.inputValue() === "Unsubmitted after crash");
  await restored.focus(); await restored.blur();
  await reopened.waitForTimeout(1800);
  check("blur and pause do not commit", (await scene(reopened)).document.title === "Before crash");
  await restored.focus(); await restored.press("Enter");
  await settled(reopened);
  check("Enter commits the recovered title", (await scene(reopened)).document.title === "Unsubmitted after crash");
  await focusCanvas(reopened);
  await reopened.keyboard.press(`${mod}+z`);
  await settled(reopened);
  check("undo returns the published title", (await scene(reopened)).document.title === "Before crash");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const report = await journey("note-title-crash-recovery", noteTitleCrashRecovery);
  process.exitCode = report.failed || !report.passed || report.faults.length ? 1 : 0;
}
