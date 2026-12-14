import { runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";

await runSteps(["probe"], { probe: async (browser: Browser) => {
  const pane = await session(browser, "en-US", "details-dom-1710");
  try {
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]');
    const rows = await root.evaluate(element => [...element.querySelectorAll("input,textarea,button,[role=button],[role=treeitem]")].map(node => ({ tag: node.tagName, id: node.id, label: node.getAttribute("aria-label"), role: node.getAttribute("role"), text: node.textContent?.trim().slice(0, 100), value: (node as HTMLInputElement).value, expanded: node.getAttribute("aria-expanded") })));
    verdicts.push({ step: "Details DOM", pass: true, evidence: { rows } });
  } finally { await pane.context.close(); }
} });
