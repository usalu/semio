import { labels, runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";
async function probe(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `inline-${language}`, { width: 1600, height: 600 });
  try {
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]'), tree = root.locator('[data-slot="tree"]').first();
    const menu = root.locator('[id$="stdio-snapshot-details-root-add-untyped"][role="button"]');
    await menu.click();
    const before = (await pane.notices()).length;
    await root.locator('[id$="stdio-snapshot-details-root-add-0"]').click({ timeout: 10000 });
    await pane.page.waitForTimeout(1000);
    const notices = (await pane.notices()).slice(before), alerts = await pane.alerts();
    await pane.setTitle(language, "Initial title");
    const field = root.locator('input[id$="sd-641361a1ce771173-text"]');
    for (let i = 0; i < 15 && !(await field.isVisible()); i++) { await tree.evaluate(e => e.scrollBy({ top: 180, behavior: "instant" })); await pane.page.waitForTimeout(500); }
    await field.waitFor({ state: "visible", timeout: 10000 });
    const previous = await field.inputValue(), title = language === "en" ? "Details Title" : "Detailtitel";
    await field.fill(title); await field.press("Enter");
    for (const deadline = Date.now() + 15000; Date.now() < deadline && await pane.titleValue(language) !== title; ) await pane.page.waitForTimeout(500);
    verdicts.push({ step: `inline ${language}`, pass: await pane.titleValue(language) === title, evidence: { previous, title: await pane.titleValue(language), notices, alerts, faults: pane.faults, valueLabel: labels[language].title } });
  } finally { await pane.context.close(); }
}
await runSteps(["en", "de"], { en: browser => probe(browser, "en"), de: browser => probe(browser, "de") });
