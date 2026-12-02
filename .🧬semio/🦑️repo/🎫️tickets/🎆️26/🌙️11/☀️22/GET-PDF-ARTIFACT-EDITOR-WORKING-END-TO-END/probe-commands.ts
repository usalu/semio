import { clickUncovered, out, runSteps, session, verdicts } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser } from "playwright";

/** 🔬️ Probe: every command row of the footer Command panel (ids and labels) before and after pressing the Command category chip, to re-derive the `shell` Set Layout selector. */
async function dump(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-commands");
  try {
    const rows = () => pane.page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id^="command."]')].map(element => `${element.id.replace(/^command\.app\.stdio-pdf\.s\.stdio\.pdf@1\.7\/\*#editor\./u, "app:")} | ${(element.textContent ?? "").trim().slice(0, 40)}`));
    const before = await rows();
    const chip = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.category"],[id*="framework.panelTab"]')].map(element => `${element.id} ${(element as HTMLElement).offsetParent === null ? "hidden" : "shown"}`));
    const pressed = await clickUncovered(pane.page, `[id="framework.category.command"]`);
    await pane.page.waitForTimeout(2500);
    const after = await rows();
    const layout = await pane.page.getByText(/Layout/u).evaluateAll(elements => elements.map(element => `${element.tagName}#${element.id.slice(-60)} ${(element.textContent ?? "").slice(0, 50)} visible=${(element as HTMLElement).offsetParent !== null}`));
    await pane.shot("probe-commands");
    const result = { before, chip, pressed, after: after.length, layoutMatches: layout, afterRows: after.filter(row => !row.startsWith("app:")).slice(0, 40) };
    await writeFile(join(out, "probe-commands.json"), JSON.stringify(result, null, 1));
    verdicts.push({ step: "probe-commands", pass: true, evidence: { count: before.length } });
  } finally { await pane.context.close(); }
}
await runSteps(["dump"], { dump });
