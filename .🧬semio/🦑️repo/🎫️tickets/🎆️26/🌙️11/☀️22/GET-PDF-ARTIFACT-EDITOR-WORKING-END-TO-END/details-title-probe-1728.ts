import { runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";

await runSteps(["probe"], { probe: async (browser: Browser) => {
  const pane = await session(browser, "en-US", "details-title-probe-1728");
  try {
    await pane.setTitle("en", "Initial title");
    await pane.page.waitForTimeout(1000);
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]');
    const scans = [];
    for (let i = 0; i < 12; i++) {
      scans.push(await root.evaluate(element => ({ rows: [...element.querySelectorAll('[role="treeitem"]')].map(node => ({ id: node.id, text: node.textContent?.trim().slice(0, 100), expanded: node.getAttribute("aria-expanded") })), windows: [...element.querySelectorAll('[data-tree-window-key]')].map(node => ({ key: node.getAttribute("data-tree-window-key"), offset: node.getAttribute("data-tree-window-offset"), length: node.getAttribute("data-tree-window-length"), total: node.getAttribute("data-tree-window-total") })) })));
      await root.locator('[data-tree-window-key="stdio-snapshot-details-fields"]').evaluate(element => { let p = element.parentElement; while (p && !(p.scrollHeight > p.clientHeight && /auto|scroll/u.test(getComputedStyle(p).overflowY))) p = p.parentElement; p?.scrollBy({ top: 350, behavior: "instant" }); });
      await pane.page.waitForTimeout(350);
    }
    verdicts.push({ step: "Details title probe", pass: true, evidence: { scans } });
  } finally { await pane.context.close(); }
} });
