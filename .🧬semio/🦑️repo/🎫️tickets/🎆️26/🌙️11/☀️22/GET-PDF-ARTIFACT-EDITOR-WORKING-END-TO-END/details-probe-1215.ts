import { fixture, runSteps, session, verdicts } from "./journey-kit.ts";

await runSteps(["probe"], { probe: async browser => {
  const pane = await session(browser, "en-US", "details-probe");
  try {
    const failedResponses: { url: string; status: number }[] = [];
    pane.page.on("response", response => { if (response.status() >= 400) failedResponses.push({ url: response.url(), status: response.status() }); });
    const opened = await pane.open(fixture);
    await pane.page.getByRole("tab", { name: "Details", exact: true }).first().click();
    await pane.page.locator('[role="tree"]').first().waitFor({ state: "visible", timeout: 30_000 }).catch(() => undefined);
    const body = await pane.page.evaluate(() => [...document.querySelectorAll('[role="tree"], [role="treeitem"], [data-window-id], [data-ui-node-key]')].map(e => ({ tag: e.tagName, role: e.getAttribute("role"), id: e.id, key: e.getAttribute("data-ui-node-key"), window: e.getAttribute("data-window-id"), expanded: e.getAttribute("aria-expanded"), label: e.getAttribute("aria-label"), text: (e.textContent ?? "").trim().slice(0, 100) })).filter(e => e.id.includes("snapshot") || e.key?.startsWith("sd-") || e.role === "tree").slice(0, 120));
    const tabs = await pane.page.getByRole("tab").evaluateAll(nodes => nodes.map(e => ({ text: e.textContent, id: e.id, selected: e.getAttribute("aria-selected"), controls: e.getAttribute("aria-controls") })));
    const text = (await pane.page.locator("body").innerText()).slice(0, 4000);
    verdicts.push({ step: "Details rendered tree probe", pass: body.some(node => node.role === "tree"), evidence: { opened, tabs, text, body, failedResponses } });
  } finally { await pane.context.close(); }
} });
