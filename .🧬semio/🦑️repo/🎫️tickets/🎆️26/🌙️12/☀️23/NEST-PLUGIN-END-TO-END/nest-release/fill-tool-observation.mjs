import assert from "node:assert/strict";
import { saveAndReloadPallet } from "./cold-restore-observation.mjs";

export async function inspectFillTool(page, { execute = false, awaitReady, startupTimeout, beforeReload } = {}) {
  await page.getByRole("button", { name: "Tool", exact: true }).click();
  const fill = page.getByRole("tab", { name: "Fill Remaining", exact: true });
  await fill.waitFor({ state: "visible" });
  await fill.click();
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  const ready = page.locator('[data-ui-node-key="framework.toolRun.ready"][aria-label="Fill Remaining"]');
  await ready.waitFor({ state: "visible" });
  await ready.locator('[data-ui-node-key="framework.toolRun.ready.toolRunStart"]').waitFor({ state: "visible" });
  const evidence = { modeTool: "fill-volume", label: "Fill Remaining", readyControlVisible: true };
  if (!execute) return evidence;
  const row = page.getByRole("row").filter({ hasText: /^Placed copies/ }).first();
  const count = async () => {
    const text = (await row.innerText()).replace(/\s+/g, " ");
    const match = text.match(/Placed copies\s*(\d+)/);
    if (!match) throw new Error(`Cannot read placed count: ${text}`);
    return Number(match[1]);
  };
  evidence.before = await count();
  await ready.locator("[data-ui-node-key=\"framework.toolRun.ready.toolRunStart\"]").click();
  const status = page.locator("[data-ui-node-key^=\"framework.toolRun.\"][data-ui-node-key$=\".status\"]:not([data-ui-node-key=\"framework.toolRun.ready.status\"])").first();
  await status.waitFor({ state: "visible" });
  evidence.run = await status.getAttribute("data-ui-node-key");
  await status.filter({ hasText: /^Finalized/ }).waitFor({ state: "visible", timeout: 90000 });
  await page.waitForFunction(({ before }) => {
    const rows = [...document.querySelectorAll("tr,[role=row]")];
    return rows.some(row => { const match = (row.textContent || "").match(/Placed copies\s*(\d+)/); return match && Number(match[1]) > before; });
  }, { before: evidence.before }, { timeout: 90000 });
  evidence.after = await count();
  evidence.status = (await status.innerText()).trim();
  await beforeReload?.();
  await saveAndReloadPallet(page, { awaitReady, startupTimeout });
  await row.waitFor({ state: "visible", timeout: startupTimeout });
  evidence.restored = await count();
  assert.equal(evidence.restored, evidence.after, "Saved Fill placements must persist across reload");
  evidence.outcome = "placed count increased and persisted";
  return evidence;
}
