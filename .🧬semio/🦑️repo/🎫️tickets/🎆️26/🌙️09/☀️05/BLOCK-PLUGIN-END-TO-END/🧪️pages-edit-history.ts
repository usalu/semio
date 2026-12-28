import assert from "node:assert/strict";
import { chromium } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

if (process.argv[2] === "--help") {
  console.log("Usage: bun 🧪️pages-edit-history.ts <loopback-release-origin> [chromium-channel]");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const url = new URL("/block2d/", origin);
url.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  try {
    assert.ok((await page.goto(url.href))?.ok());
    const board = page.locator("[data-surface-id=\"window:block2d-board\"][data-drawing-surface]:visible").first();
    await board.locator("canvas").first().waitFor({ timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const byKey = (key: string) => page.locator(`[role="treeitem"][data-ui-node-key="${key}"]`);
    if (!await byKey(fixture.originalRowKey).count()) {
      const panelName = /^(Artifact|Document)$/;
      await page.getByRole("treeitem", { name: panelName }).or(page.getByRole("button", { name: panelName })).first().click({ timeout: 10_000 });
    }
    const section = page.locator(`[data-tree-window-key="${fixture.sectionKey}"]`);
    if (!await section.count()) await page.getByText(/^Handle Kinds$/i, { exact: true }).click();
    await section.waitFor({ state: "attached", timeout: 10_000 });
    for (const id of fixture.originalKindIds) await byKey(`handleKind:${id}`).waitFor({ state: "attached", timeout: 10_000 });
    const created = byKey(fixture.createdRowKey);
    assert.equal(await created.count(), 0, "fresh example must not already have the new row");
    await board.focus();
    await page.keyboard.press("ControlOrMeta+P");
    const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
    await dialog.getByRole("combobox").fill("Add Handle Kind");
    const command = dialog.locator("[data-command-item-id$=\".addHandleKind\"]");
    await command.waitFor({ state: "visible" });
    assert.equal(await command.getAttribute("role"), "option");
    assert.equal(await command.getAttribute("aria-label"), "Add Handle Kind");
    await command.click();
    await created.waitFor({ state: "attached", timeout: 15_000 });
    await created.scrollIntoViewIfNeeded();
    assert.equal((await created.innerText()).includes(fixture.createdId), true);
    await board.focus();
    await page.keyboard.press("ControlOrMeta+Z");
    await created.waitFor({ state: "detached", timeout: 15_000 });
    await byKey(fixture.originalRowKey).waitFor({ state: "attached", timeout: 10_000 });
    await board.focus();
    await page.keyboard.press("ControlOrMeta+Shift+Z");
    await created.waitFor({ state: "attached", timeout: 15_000 });
    await created.scrollIntoViewIfNeeded();
    assert.equal((await created.innerText()).includes(fixture.createdId), true);
    assert.deepEqual(errors, []);
    console.log(`Block 2D: Add Handle Kind, Undo and Redo preserved the authored row ${fixture.createdRowKey}`);
  } catch (error) {
    const visibleText = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
    console.error(JSON.stringify({ url: page.url(), errors, visibleText: visibleText.trim().slice(0, 2000) }));
    throw error;
  }
} finally {
  await browser.close();
}
