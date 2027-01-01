import assert from "node:assert/strict";

export class ResidentStockInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "ResidentStockInconclusive"; this.evidence = evidence; }
}

export async function inspectResidentStock(page, { startupTimeout = 90000, dimension = "3d", kind = "part" } = {}) {
  assert.ok(["2d", "3d"].includes(dimension));
  assert.ok(kind === "part" || kind === "stock");
  const entity = kind === "part" ? "part" : dimension === "2d" ? "stock" : "container";
  const evidence = { dimension, entity, settings: {}, samples: [], item: `${entity}-1` };
  const field = (key) => page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.${key}.control"]`);
  const settings = [...(dimension === "3d" ? [["stallRounds", "10000"]] : []), ["workLimit", "1000000"]];
  if (!await field(settings[0][0]).isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  for (const [key, value] of settings) {
    await field(key).waitFor({ state: "visible", timeout: startupTimeout });
    await field(key).fill(value);
    await field(key).press("Enter");
  }
  for (const [key, value] of settings) {
    evidence.settings[key] = await field(key).inputValue();
    assert.equal(evidence.settings[key], value, `${key} must be committed`);
  }
  const start = page.getByRole("button", { name: "Start", exact: true });
  if (!await start.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  const previous = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")));
  await start.click();
  await page.waitForFunction(previous => [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].some(node => /^framework\.toolRun\.\d+\.status$/.test(node.getAttribute("data-ui-node-key") ?? "") && !previous.includes(node.getAttribute("data-ui-node-key"))), previous, { timeout: startupTimeout });
  evidence.runStatusKey = await page.evaluate(previous => [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].map(node => node.getAttribute("data-ui-node-key")).find(key => /^framework\.toolRun\.\d+\.status$/.test(key ?? "") && !previous.includes(key)), previous);
  assert.match(evidence.runStatusKey ?? "", /^framework\.toolRun\.\d+\.status$/);
  const status = page.locator(`[data-ui-node-key="${evidence.runStatusKey}"]`);
  const running = async (label) => {
    if (!await status.isVisible()) await page.getByRole("button", { name: "Tool runs", exact: true }).click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    evidence.samples.push({ label, status: text, at: new Date().toISOString() });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new ResidentStockInconclusive(`${label}: the run finished before the live assertion completed`, evidence);
    assert.match(text, /^Running\b/, `${label}: expected the same run to remain Running`);
  };
  const add = page.locator(`[data-ui-node-key="nest-nest${dimension}-artifact.add-${entity}"]:visible`).first();
  const part = page.locator(`[data-ui-node-key="${entity}:${evidence.item}"]:visible`).first();
  const openTree = async () => {
    if (!await add.isVisible()) await page.getByRole("button", { name: "Artifact", exact: true }).click();
    await add.waitFor({ state: "visible", timeout: startupTimeout });
  };
  await running("before add");
  try {
    await openTree();
    assert.equal(await part.count(), 0, `${evidence.item} must be absent before adding to the example`);
    const label = add.getByText(`Add ${entity}`, { exact: true });
    if (await label.count()) await label.first().click(); else await add.click();
    await part.waitFor({ state: "visible", timeout: startupTimeout });
  } catch (error) { await running("add did not become visible"); throw error; }
  await running("after add");
  try {
    await openTree();
    await part.waitFor({ state: "visible", timeout: startupTimeout });
    const treeLabel = part.locator('[data-slot="tree-label"]').first();
    if (await treeLabel.count()) await treeLabel.click(); else await part.getByText(evidence.item, { exact: true }).first().click();
    const deletion = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.delete-${entity}"]:visible`).first();
    if (!await deletion.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await deletion.waitFor({ state: "visible", timeout: startupTimeout });
    await page.waitForFunction((dimension) => document.querySelector(`[data-ui-node-key="nest-nest${dimension}-inspector.label.control"]`)?.value === "", dimension, { timeout: startupTimeout });
    const label = deletion.getByText(`Delete ${entity}`, { exact: true });
    if (await label.count()) await label.first().click(); else await deletion.click();
    await openTree();
    await part.waitFor({ state: "hidden", timeout: startupTimeout });
  } catch (error) { await running("delete did not become visible"); throw error; }
  await running("after delete");
  evidence.outcome = "passed";
  return evidence;
}
