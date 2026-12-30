import assert from "node:assert/strict";
import cases from "./pages-restock-example.json" with { type: "json" };
import { dismissIntroduction } from "./pages-details.mjs";

/** 📍️ Observe only newly mounted operation groups in the current Pool panel. */
export function observeRestockPool(pool, commandLabel) {
  const view = pool.ownerDocument.defaultView;
  const keys = (visibleOnly = false) => [...pool.querySelectorAll('[data-ui-node-key^="framework.operation."]')]
    .filter(node => node.getAttribute("aria-label") === commandLabel)
    .filter(node => !visibleOnly || (node.getClientRects().length > 0 && !node.closest('[aria-hidden="true"]') && view.getComputedStyle(node).visibility !== "hidden"))
    .map(node => node.getAttribute("data-ui-node-key"))
    .filter(key => /^framework\.operation\.[a-f0-9]{16}$/u.test(key));
  const baseline = new Set(keys());
  const sample = () => observation.operationKey ??= keys(true).find(key => !baseline.has(key)) ?? null;
  const observation = { operationKey: null, sample, stop: () => observer.disconnect() };
  const observer = new view.MutationObserver(sample);
  view.semioRestockObservation = observation;
  observer.observe(pool, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-ui-node-key", "aria-label"] });
}

/** 🧺 Exercises the real restock and example picker in one desktop document. */
export async function exerciseRestockExample(page, labels) {
  const terms = cases.find(entry => entry.locale === labels.locale);
  assert.ok(terms, `Missing example terms for ${labels.locale}`);
  const pool = page.getByRole("tabpanel", { name: labels.pool, exact: true });
  const rows = pool.locator("tbody tr");
  await rows.first().waitFor({ timeout: 120_000 });
  await dismissIntroduction(page, labels);
  const initialRows = await rows.count();
  const poolElement = await pool.elementHandle();
  const picker = page.locator('[id="playground.navbar.fixture"]');
  const choose = async name => {
    const before = await picker.getAttribute("data-commit-sequence");
    await picker.click({ timeout: 30_000 });
    await page.getByRole("option", { name, exact: true }).click({ timeout: 30_000 });
    const commit = await page.waitForFunction(({ name, before }) => {
      const current = document.getElementById("playground.navbar.fixture");
      const sequence = current?.getAttribute("data-commit-sequence");
      const number = Number(sequence);
      return current?.textContent?.trim() === name && sequence !== before && Number.isSafeInteger(number) && number > 0 && number;
    }, { name, before }, { timeout: 180_000 });
    return commit.jsonValue();
  };
  await pool.evaluate(observeRestockPool, terms.restock);
  let operationKey;
  try {
    await pool.locator('[id$="/sourcing-pool-restock"]').click({ timeout: 30_000 });
    await page.waitForFunction(({ poolElement, initialRows }) =>
      Boolean(window.semioRestockObservation?.sample()) || poolElement.querySelectorAll("tbody tr").length > initialRows,
    { poolElement, initialRows }, { timeout: 150_000 });
    operationKey = await page.evaluate(() => window.semioRestockObservation.operationKey);
  } finally {
    await page.evaluate(() => {
      window.semioRestockObservation?.stop();
      delete window.semioRestockObservation;
    });
  }
  const rowsAfterRestockSignal = await rows.count();
  const emptyCommit = await choose(terms.none);
  await rows.first().waitFor({ state: "detached", timeout: 180_000 });
  const viewer = page.locator('[id="playground.navbar.roles.viewer"]');
  const editor = page.locator('[id="playground.navbar.roles.editor"]');
  await viewer.click({ timeout: 30_000 });
  await page.locator('[id="playground.navbar.roles.viewer"][aria-pressed="true"]').waitFor({ timeout: 130_000 });
  await editor.click({ timeout: 30_000 });
  await page.locator('[id="playground.navbar.roles.editor"][aria-pressed="true"]').waitFor({ timeout: 130_000 });
  if (operationKey) await pool.locator(`[data-ui-node-key="${operationKey}"]`).waitFor({ state: "detached", timeout: 150_000 });
  const emptyRows = await rows.count();
  assert.equal(emptyRows, 0, "A superseded restock repopulated the empty document");
  assert.equal((await picker.innerText()).trim(), terms.none);
  const restoredCommit = await choose(terms.example);
  await rows.first().waitFor({ timeout: 180_000 });
  assert.equal((await picker.innerText()).trim(), terms.example);
  return { locale: labels.locale, initialRows, operationKey, rowsAfterRestockSignal, emptyRows, emptyCommit, viewerPressed: true, editorPressed: true, restoredExample: terms.example, restoredCommit, restoredRows: await rows.count() };
}
