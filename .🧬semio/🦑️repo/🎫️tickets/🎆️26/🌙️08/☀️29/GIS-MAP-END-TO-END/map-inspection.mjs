import assert from "node:assert/strict";

const selector = '[id="panel:framework.panel.inspection/gis2d-play-inspector.positions-count"] [data-slot="tree-description"]';

export async function readMapPositions(page, timeout) {
  const description = page.locator(selector);
  await description.filter({ hasText: /^\s*\d+\s*$/u }).waitFor({ state: "visible", timeout });
  const count = Number((await description.innerText()).trim());
  assert(Number.isSafeInteger(count), "Map positions count must be a safe integer");
  return count;
}

export async function waitForMapPositions(page, expected, timeout) {
  assert(Number.isSafeInteger(expected) && expected >= 0);
  await page.locator(selector).filter({ hasText: new RegExp('^\\s*' + expected + '\\s*$', 'u') }).waitFor({ state: "visible", timeout });
}
