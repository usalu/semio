import assert from "node:assert/strict";

export class LivePinInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "LivePinInconclusive"; this.evidence = evidence; }
}

export async function inspectLivePin(page, { configured = false, startupTimeout = 90000 } = {}) {
  const evidence = { configured, settings: {}, samples: [], copy: "carton-large#0" };
  if (configured) {
    const settings = [["stallRounds", "10000"], ["workLimit", "1000000"]];
    const field = (key) => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`);
    if (!await field(settings[0][0]).isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    for (const [key, value] of settings) {
      await field(key).waitFor({ state: "visible" });
      await field(key).fill(value);
      await field(key).press("Enter");
      await page.waitForFunction(({ key, value }) => document.querySelector(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`)?.value === value, { key, value });
    }
    await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await page.getByRole("button", { name: "Inspection", exact: true }).click();
    for (const [key, value] of settings) {
      await field(key).waitFor({ state: "visible" });
      evidence.settings[key] = await field(key).inputValue();
      assert.equal(evidence.settings[key], value, `${key} must remain committed after panel remount`);
    }
  }
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  await page.locator("[data-ui-node-key=\"framework.toolRun.ready.toolRunStart\"]").click();
  const initial = page.locator("[data-ui-node-key^=\"framework.toolRun.\"][data-ui-node-key$=\".status\"]:not([data-ui-node-key=\"framework.toolRun.ready.status\"]):visible").first();
  await initial.waitFor({ state: "visible", timeout: startupTimeout });
  const key = await initial.getAttribute("data-ui-node-key");
  assert.match(key ?? "", /^framework\.toolRun\.\d+\.status$/);
  evidence.runStatusKey = key;
  const status = page.locator(`[data-ui-node-key="${key}"]`);
  const running = async (label) => {
    if (!await status.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await status.waitFor({ state: "visible" });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ label, status: text, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new LivePinInconclusive(`${label}: the run finished before the live assertion completed`, evidence);
    assert.match(text, /^Running\b/, `${label}: expected the same run to remain Running`);
  };
  const selectCopy = async () => {
    const copy = page.getByRole("treeitem", { name: evidence.copy, exact: true });
    if (!await copy.isVisible()) await page.getByRole("button", { name: "Artifact", exact: true }).click();
    await copy.waitFor({ state: "visible" });
    await copy.locator("[data-slot=\"tree-label\"]").first().click();
    const state = page.locator("[data-ui-node-key=\"nest-nest3d-inspector.state\"]").first();
    if (!await state.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await state.waitFor({ state: "visible" });
    return state;
  };
  const change = async (action, expected) => {
    const state = await selectCopy();
    const button = page.locator(`[data-ui-node-key="nest-nest3d-inspector.${action}"]`).first();
    if (await button.isVisible()) await button.getByText(action === "pin" ? "Pin" : "Unpin", { exact: true }).click();
    else { await page.getByRole("tab", { name: "Layout", exact: true }).focus(); await page.keyboard.press(action === "pin" ? "p" : "u"); }
    await state.filter({ hasText: expected }).waitFor({ state: "visible" });
  };
  await running("before unpin");
  try { const state = await selectCopy(); await state.filter({ hasText: "pinned [P]" }).waitFor({ state: "visible" }); await change("unpin", "free"); }
  catch (error) { await running("unpin did not become visible"); throw error; }
  await running("after unpin");
  try { await change("pin", "pinned [P]"); }
  catch (error) { await running("pin did not become visible"); throw error; }
  await running("after repin");
  evidence.outcome = "passed";
  return evidence;
}
