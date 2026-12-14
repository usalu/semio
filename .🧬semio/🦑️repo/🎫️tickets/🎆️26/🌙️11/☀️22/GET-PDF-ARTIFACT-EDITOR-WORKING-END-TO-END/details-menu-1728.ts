import { runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";

await runSteps(["probe"], { probe: async (browser: Browser) => {
  const pane = await session(browser, "en-US", "details-menu-1728");
  try {
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]');
    const menu = root.locator('[id$="stdio-snapshot-details-root-add-untyped"][role="button"]');
    await menu.click();
    await pane.page.waitForTimeout(1000);
    const rows = await root.evaluate(element => [...element.querySelectorAll('[role="treeitem"]')].map(node => ({ id: node.id, text: node.textContent?.trim().slice(0, 100), label: node.getAttribute("aria-label") })));
    verdicts.push({ step: "Details menu", pass: true, evidence: { rows } });
  } finally { await pane.context.close(); }
} });
