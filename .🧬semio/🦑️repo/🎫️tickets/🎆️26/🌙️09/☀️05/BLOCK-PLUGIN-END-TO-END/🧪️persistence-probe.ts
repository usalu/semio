import { chromium } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

const url = new URL("/block2d/", process.argv[2]);
url.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await page.goto(url.href);
  const board = page.locator('[data-surface-id="window:block2d-board"][data-drawing-surface]:visible').first();
  await board.locator("canvas").first().waitFor({ timeout: 45000 });
  await page.locator('[data-semio-document-switch]').waitFor({ state: "hidden", timeout: 45000 });
  const row = page.locator(`[role="treeitem"][data-ui-node-key="${fixture.createdRowKey}"]`);
  if (!await page.locator(`[role="treeitem"][data-ui-node-key="${fixture.originalRowKey}"]`).count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click();
  await board.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill("Add Handle Kind");
  await dialog.locator('[data-command-item-id$=".addHandleKind"]').click();
  await row.waitFor({ state: "attached", timeout: 15000 });
  await page.waitForTimeout(5000);
  const storage = () => page.evaluate(async () => ({ databases: await indexedDB.databases(), local: { ...localStorage }, session: { ...sessionStorage }, states: Array.from(document.querySelectorAll('[data-semio-save-state]'), el => el.getAttribute('data-semio-save-state')) }));
  const before = await storage();
  await page.reload();
  await board.locator("canvas").first().waitFor({ timeout: 45000 });
  await page.locator('[data-semio-document-switch]').waitFor({ state: "hidden", timeout: 45000 });
  await page.waitForTimeout(3000);
  const after = await storage();
  console.log(JSON.stringify({ before, after, rowAfterReload: await row.count(), body: (await page.locator('body').innerText()).slice(0, 1000) }));
} finally { await browser.close(); }
