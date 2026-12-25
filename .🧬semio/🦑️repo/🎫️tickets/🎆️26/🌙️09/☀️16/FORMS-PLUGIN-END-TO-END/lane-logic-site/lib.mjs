export const node = (page, key) => page.locator(`[data-ui-node-key="${key}"]`).first();
export const panel = async (page, name) => {
  const open = page.locator(`[data-slot="panel"][data-active-tab-id="framework.panel.${name}"][data-panel-visible="true"]`).first();
  if (!(await open.isVisible())) await page.locator(`[id="framework.panel.${name}"]`).first().click();
  await page.waitForTimeout(1500);
  return open;
};
export const tryText = async page => (await node(page, "forms-try").innerText()).replace(/\n+/g, " | ").slice(0, 900);
export const keys = (page, prefix) => page.evaluate(p => [...document.querySelectorAll(`[data-ui-node-key^="${p}"]`)].map(e => e.getAttribute("data-ui-node-key")).slice(0, 60), prefix);
