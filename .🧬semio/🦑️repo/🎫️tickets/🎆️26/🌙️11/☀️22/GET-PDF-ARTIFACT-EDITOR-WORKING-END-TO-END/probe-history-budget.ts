import { out, runSteps, session, verdicts } from "./journey-kit.ts";
import { appendFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser } from "playwright";

/** 🔬️ Probe: opens the History panel editor on the Set document info entry after N inserted texts and records the entry count and whether the editor form renders, to test the per-surface 128-node budget hypothesis. */
const run = (inserts: number) => async (browser: Browser) => {
  const pane = await session(browser, "en-US", `history-budget-${inserts}`);
  const { raiseHistory } = await import(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts"));
  try {
    await pane.setTitle("en", "Probe Title");
    for (let index = 1; index <= inserts; index++) await pane.insertText(`Witness ${index}`);
    await raiseHistory(pane.page);
    await pane.page.waitForTimeout(2000);
    const entries = await pane.page.locator('[id*="framework.history.entry."]').count();
    const entry = pane.page.locator(`[id*="framework.history.entry."]`).filter({ hasText: /Set document info/u }).first();
    await entry.locator("button").first().click({ timeout: 20_000 });
    await pane.page.locator(`[id*="framework.history.mutation."]`).filter({ hasText: /Set document info/u }).first().getByRole("button", { name: /^Edit$/u }).click({ timeout: 20_000 });
    await pane.page.waitForTimeout(4000);
    const editor = await pane.page.locator('[id*="framework.history.editor.input.info.title"]').count();
    const nodes = await pane.page.evaluate(() => document.querySelector('[id="panel:framework.panel.history"]')?.querySelectorAll("*").length ?? -1);
    await appendFile(join(out, "history-budget.txt"), `inserts=${inserts} entries=${entries} editorInputs=${editor} historyDomNodes=${nodes}\n`);
    verdicts.push({ step: `history-budget-${inserts}`, pass: true, evidence: { entries, editor, nodes } });
  } finally { await pane.context.close(); }
};
await runSteps(["h0", "h1", "h2", "h4"], { h0: run(0), h1: run(1), h2: run(2), h4: run(4) });
