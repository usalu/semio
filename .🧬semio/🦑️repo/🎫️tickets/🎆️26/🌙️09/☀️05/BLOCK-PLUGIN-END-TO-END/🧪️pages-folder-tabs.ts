import assert from "node:assert/strict";
import { chromium, type Page } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const route = new URL("/block2d/", origin);
const example = new URL(route);
example.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });

const ready = async (page: Page, role: "editor" | "viewer" = "editor") => {
  const boardId = role === "viewer" ? "block2d-view-board" : "block2d-board";
  const board = page.locator(`[data-surface-id="window:${boardId}"]:visible`).first();
  await board.locator("canvas").first().waitFor({ timeout: 45_000 });
  await Promise.all(["[data-semio-document-switch]", "[data-semio-browser-document-opening]"].map(selector => page.locator(selector).waitFor({ state: "hidden", timeout: 45_000 })));
  return board;
};
const handleRows = (page: Page) => page.locator('[role="treeitem"][data-ui-node-key^="handle:"]');
const kind = (page: Page, id: string) => page.locator(`[role="treeitem"][data-ui-node-key="handleKind:${id}"]`);
const showArtifact = async (page: Page) => {
  const original = kind(page, "b-l");
  if (!await original.count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click({ timeout: 10_000 });
  await original.waitFor({ timeout: 20_000 });
};
const command = async (page: Page, title: string, id: string) => {
  await (await ready(page)).focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill(title);
  await dialog.locator(`[data-command-item-id$=".${id}"]`).click({ timeout: 10_000 });
};
const addKind = (page: Page) => command(page, "Add Handle Kind", "addHandleKind");
const viewerCanvas = async (page: Page) => (await ready(page, "viewer")).locator("canvas").first();
const picture = async (page: Page) => (await viewerCanvas(page)).screenshot({ animations: "disabled", timeout: 8_000 });
const livePicture = async (page: Page, before: Buffer) => {
  const end = performance.now() + 30_000;
  let previous: Buffer | undefined;
  while (performance.now() < end) {
    const current = await picture(page);
    if (!current.equals(before) && previous?.equals(current)) return;
    previous = current;
    await page.waitForTimeout(300);
  }
  throw new Error("The attached viewer did not draw the newly added handle");
};

try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const errors: string[] = [];
  const writer = await context.newPage();
  const follower = await context.newPage();
  for (const page of [writer, follower]) page.on("pageerror", error => errors.push(error.message));
  const saved = (page: Page) => page.locator('[data-semio-save-state="saved"]');
  try {
    assert.ok((await writer.goto(example.href))?.ok());
    await ready(writer);
    await showArtifact(writer);
    assert.equal(await kind(writer, fixture.createdId).count(), 0);
    await addKind(writer);
    await kind(writer, fixture.createdId).waitFor({ timeout: 15_000 });
    await saved(writer).waitFor({ timeout: 30_000 });

    assert.ok((await follower.goto(route.href))?.ok());
    await ready(follower, "viewer");
    await follower.locator('[data-semio-save-state="browser-follower"]').waitFor({ timeout: 30_000 });
    assert.ok(await saved(writer).isVisible());
    const before = await picture(follower);
    const priorHandles = await handleRows(writer).count();
    assert.ok(priorHandles > 0);
    await addKind(writer);
    await kind(writer, fixture.liveFollowId).waitFor({ timeout: 20_000 });
    await saved(writer).waitFor({ timeout: 30_000 });
    await command(writer, "Add Handle", "addHandle");
    await handleRows(writer).nth(priorHandles).waitFor({ timeout: 20_000 });
    assert.equal(await handleRows(writer).count(), priorHandles + 1);
    await saved(writer).waitFor({ timeout: 30_000 });
    await livePicture(follower, before);
    await follower.locator('[data-semio-save-state="browser-follower"]').waitFor({ timeout: 30_000 });
    await writer.close();
    await saved(follower).waitFor({ timeout: 45_000 });
    await showArtifact(follower);
    await kind(follower, fixture.liveFollowId).waitFor({ timeout: 20_000 });
    assert.equal(await handleRows(follower).count(), priorHandles + 1);
    await addKind(follower);
    await kind(follower, fixture.takeoverId).waitFor({ timeout: 20_000 });
    await saved(follower).waitFor({ timeout: 30_000 });
    await (await ready(follower)).focus();
    await follower.keyboard.press("ControlOrMeta+P");
    const palette = follower.getByRole("dialog").filter({ has: follower.getByRole("combobox") });
    await palette.getByRole("combobox").fill("Documents");
    await palette.locator('[data-command-item-id="documents.show"]').click({ timeout: 10_000 });
    const library = follower.locator("[data-semio-document-library]");
    await library.locator("[data-semio-document-id]").first().waitFor({ timeout: 15_000 });
    assert.equal(await library.locator('[data-semio-action="open"]').filter({ hasText: /^Recovered drawing/i }).count(), 0);
    assert.deepEqual(errors, []);
    console.log("Block 2D: the second tab received a live save, retained it during takeover, and saved its next edit");
  } catch (error) {
    for (const page of [writer, follower]) if (!page.isClosed()) {
      const storage = await page.locator("[data-semio-save-state]").getAttribute("data-semio-save-state", { timeout: 2_000 }).catch(() => null);
      const text = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
      console.error(JSON.stringify({ url: page.url(), storage, errors, text: text.trim().slice(0, 1000) }));
    }
    throw error;
  } finally { await context.close(); }
} finally { await browser.close(); }
