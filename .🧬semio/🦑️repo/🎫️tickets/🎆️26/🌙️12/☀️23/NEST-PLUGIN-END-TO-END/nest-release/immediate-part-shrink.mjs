import assert from "node:assert/strict";

export class ImmediatePartShrinkInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "ImmediatePartShrinkInconclusive"; this.evidence = evidence; }
}

/** 🔎 Evaluates immediate displayed pruning only. */
export function evaluateImmediatePartShrink(samples) {
  assert.deepEqual(samples.map(sample => sample.phase), ["before", "shrunk", "undone"]);
  for (const sample of samples) {
    assert.match(sample.run, /^framework\.toolRun\.\d+$/);
    assert.equal(sample.run, samples[0].run);
    assert.match(sample.status, /^Running\b/);
    assert.ok(sample.instances.includes("copy:carton-large#0"));
  }
  for (const [index, count, present] of [[0, 4, true], [1, 3, false], [2, 4, true]]) {
    const sample = samples[index];
    assert.equal(sample.quantity, count);
    assert.equal(sample.instances.includes("copy:carton-large#3"), present);
    if (present) assert.match(sample.state, /pinned \[P\]/);
  }
  return "immediate visible part shrink and undo";
}

/** 📦 Observes immediate pruning of the authored highest carton copy and its undo. */
export async function inspectImmediatePartShrink(page, { startNest, startupTimeout = 90000 } = {}) {
  assert.equal(typeof startNest, "function");
  const evidence = { scope: "immediate visible part shrink and undo; no fresh solver or pin reconciliation claim", samples: [] };
  const button = name => page.getByRole("button", { name, exact: true });
  const control = key => page.locator('[data-ui-node-key="nest-nest3d-inspector.' + key + '.control"]').first();
  if (!await control("workLimit").isVisible()) await button("Inspection").click();
  for (const [key, value] of [["stallRounds", "10000"], ["workLimit", "1000000"]]) {
    await control(key).waitFor({ state: "visible", timeout: startupTimeout });
    await control(key).fill(value); await control(key).press("Enter");
    assert.equal(await control(key).inputValue(), value);
  }
  const previous = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")));
  let run;
  try { run = await startNest(page, /^Running\b/); }
  catch (error) {
    const rows = await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').evaluateAll(nodes => nodes.map(node => ({ key: node.getAttribute("data-ui-node-key"), text: node.textContent?.trim() })));
    evidence.startStatuses = rows;
    if (rows.some(row => !previous.includes(row.key) && /^(Complete|Finalizing|Finalized)\b/.test(row.text || ""))) throw new ImmediatePartShrinkInconclusive("New run finished before observation", evidence);
    throw error;
  }
  assert.match(run, /^framework\.toolRun\.\d+$/);
  assert.ok(!previous.includes(run + ".status"), "Observer must use the newly started run");
  evidence.run = run;
  const status = page.locator('[data-ui-node-key="' + run + '.status"]');
  const host = page.locator(".semio-world-3d-host:visible").first();
  const state = page.locator('[data-ui-node-key="nest-nest3d-inspector.state"]:visible').first();
  const quantity = page.locator('[data-ui-node-key="nest-nest3d-inspector.quantity.control"]:visible').first();
  const row = page.locator('[data-row-id="part:carton-large"]:visible').first();
  const active = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    await status.waitFor({ state: "visible", timeout: startupTimeout });
    const text = (await status.innerText()).trim();
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) throw new ImmediatePartShrinkInconclusive(phase + ": run finished", evidence);
    assert.match(text, /^Running\b/, phase + ": same numbered run must be Running");
    return text;
  };
  const selectCopy = async () => {
    const copy = page.getByRole("treeitem", { name: "carton-large#3", exact: true });
    if (!await copy.isVisible()) await button("Artifact").click();
    await copy.waitFor({ state: "visible", timeout: startupTimeout });
    await copy.locator('[data-slot="tree-label"]').first().click();
    await page.waitForFunction(() => [...document.querySelectorAll(".semio-world-3d-host")].some(node => {
      if (!node.getClientRects().length) return false;
      try { return JSON.parse(node.getAttribute("data-guest-selection-json") || "{}").selectedIds?.includes("copy:carton-large#3"); }
      catch { return false; }
    }), null, { timeout: startupTimeout });
    if (!await state.isVisible()) await button("Inspection").click();
    await state.filter({ hasText: /pinned \[P\]/ }).waitFor({ state: "visible", timeout: startupTimeout });
    return (await state.innerText()).trim();
  };
  const selectPart = async () => {
    await page.locator('[data-slot="mode-dock-tab"][data-window-id="nest3d-parts"]').first().getByRole("tab").click();
    if (!await quantity.isVisible() && !await state.isVisible() && await button("Inspection").getAttribute("aria-pressed") !== "true") await button("Inspection").click();
    await row.getByText("Large carton", { exact: true }).click();
    await page.waitForFunction(() => [...document.querySelectorAll('[data-ui-node-key="nest-nest3d-inspector.label.control"]')].some(node => node.getClientRects().length && node.value === "Large carton"), null, { timeout: startupTimeout });
    await quantity.waitFor({ state: "visible", timeout: startupTimeout });
  };
  const sample = async (phase, expected, pinnedState = "") => {
    await host.waitFor({ state: "visible", timeout: startupTimeout });
    await page.waitForFunction(({ expected }) => {
      const host = [...document.querySelectorAll(".semio-world-3d-host")].find(node => node.getClientRects().length);
      try {
        const ids = JSON.parse(host?.getAttribute("data-instances-json") || "[]").filter(row => row.id === row.interactionId && row.meshId?.startsWith("part:")).map(row => row.id);
        return ids.includes("copy:carton-large#0") && ids.includes("copy:carton-large#3") === expected;
      } catch { return false; }
    }, { expected }, { timeout: startupTimeout });
    const instances = JSON.parse(await host.getAttribute("data-instances-json") || "[]").filter(item => item.id === item.interactionId && item.meshId?.startsWith("part:")).map(item => item.id);
    const count = Number(await quantity.inputValue());
    const text = await active(phase);
    evidence.samples.push({ phase, run, status: text, quantity: count, instances, state: pinnedState });
  };
  const undo = page.locator('[data-ui-node-key="framework.history.undo.run"]:visible').first();
  const requestUndo = async () => {
    if (!await undo.isVisible()) {
      const history = button("History");
      if (!await history.isVisible()) return false;
      await history.click();
      const mounted = await undo.waitFor({ state: "visible", timeout: Math.min(startupTimeout, 10000) }).then(() => true, () => false);
      if (!mounted) return false;
    }
    await undo.click();
    return true;
  };
  let shrinkConfirmed = false;
  try {
    await active("before selection");
    const before = await selectCopy();
    await selectPart(); assert.equal(await quantity.inputValue(), "4");
    await sample("before", true, before);
    await selectPart(); await quantity.fill("3"); await quantity.press("Enter");
    await row.getByRole("cell", { name: "3", exact: true }).waitFor({ state: "visible", timeout: startupTimeout });
    shrinkConfirmed = true;
    await sample("shrunk", false);
    if (!await requestUndo()) throw new ImmediatePartShrinkInconclusive("Undo control is unavailable after opening History", evidence);
    shrinkConfirmed = false;
    await row.getByRole("cell", { name: "4", exact: true }).waitFor({ state: "visible", timeout: startupTimeout });
    const restored = await selectCopy();
    await selectPart(); assert.equal(await quantity.inputValue(), "4");
    await sample("undone", true, restored);
    evidence.outcome = evaluateImmediatePartShrink(evidence.samples);
    return evidence;
  } catch (error) {
    if (shrinkConfirmed) {
      const requested = await requestUndo().catch(() => false);
      evidence.recovery = requested ? "undo requested after interrupted observation; restoration unverified" : "undo unavailable; quantity edit may remain applied";
    }
    if (error instanceof ImmediatePartShrinkInconclusive) throw error;
    await active("interrupted assertion");
    throw error;
  }
}
