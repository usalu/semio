import { runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";
await runSteps(["probe"], { probe: async (browser: Browser) => {
  const pane = await session(browser, "en-US", "details-scroll-probe-1729");
  try {
    await pane.setTitle("en", "Initial title");
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]');
    const info = await root.locator('[data-tree-window-key="stdio-snapshot-details-fields"]').evaluate(element => { const items = []; for (let p: Element | null = element; p; p = p.parentElement) { const e = p as HTMLElement, r = e.getBoundingClientRect(); items.push({ id: e.id, slot: e.dataset.slot, overflow: getComputedStyle(e).overflowY, top: e.scrollTop, client: e.clientHeight, scroll: e.scrollHeight, box: [r.top, r.bottom] }); } return items; });
    verdicts.push({ step: "Details scroll", pass: true, evidence: { info } });
  } finally { await pane.context.close(); }
} });
