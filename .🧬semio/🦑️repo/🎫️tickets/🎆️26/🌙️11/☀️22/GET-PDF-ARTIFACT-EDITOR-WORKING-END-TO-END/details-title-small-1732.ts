import { runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";
await runSteps(["probe"], { probe: async (browser: Browser) => {
  const pane = await session(browser, "en-US", "details-title-small-1732", { width: 1600, height: 600 });
  try {
    await pane.setTitle("en", "Initial title");
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]'), tree = root.locator('[data-slot="tree"]').first();
    const scans = [];
    for (let i = 0; i < 12; i++) {
      scans.push(await root.evaluate(element => ({ rows: [...element.querySelectorAll('[role="treeitem"]')].map(node => ({ id: node.id, text: node.textContent?.trim().slice(0, 60), expanded: node.getAttribute("aria-expanded") })), windows: [...element.querySelectorAll('[data-tree-window-key]')].map(node => ({ key: node.getAttribute("data-tree-window-key"), offset: node.getAttribute("data-tree-window-offset"), length: node.getAttribute("data-tree-window-length"), total: node.getAttribute("data-tree-window-total") })) })));
      await tree.evaluate(element => element.scrollBy({ top: 180, behavior: "instant" }));
      await pane.page.waitForTimeout(500);
    }
    verdicts.push({ step: "Details small viewport", pass: true, evidence: { scans } });
  } finally { await pane.context.close(); }
} });
