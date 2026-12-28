import assert from "node:assert/strict";
import { chromium, type Page } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const route = new URL("/block2d/", origin);
const example = new URL(route);
example.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });

const ready = async (page: Page) => {
  const board = page.locator('[data-surface-id="window:block2d-board"]:visible').first();
  await board.locator("canvas").first().waitFor({ timeout: 45_000 });
  await Promise.all(["[data-semio-document-switch]", "[data-semio-browser-document-opening]"].map(selector => page.locator(selector).waitFor({ state: "hidden", timeout: 45_000 })));
  return board;
};
const kind = (page: Page, id: string) => page.locator(`[role="treeitem"][data-ui-node-key="handleKind:${id}"]`);
const showArtifact = async (page: Page) => {
  const original = kind(page, "b-l");
  if (!await original.count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click({ timeout: 10_000 });
  await original.waitFor({ timeout: 20_000 });
};
const addKind = async (page: Page) => {
  await (await ready(page)).focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill("Add Handle Kind");
  await dialog.locator('[data-command-item-id$=".addHandleKind"]').click({ timeout: 10_000 });
};

try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const errors: string[] = [];
  const writer = await context.newPage();
  const follower = await context.newPage();
  for (const page of [writer, follower]) page.on("pageerror", error => errors.push(error.message));
  const saved = (page: Page) => page.locator('[data-semio-browser-documents="saved"]');
  try {
    assert.ok((await writer.goto(example.href))?.ok());
    await ready(writer);
    await showArtifact(writer);
    assert.equal(await kind(writer, fixture.createdId).count(), 0);
    await addKind(writer);
    await kind(writer, fixture.createdId).waitFor({ timeout: 15_000 });
    await saved(writer).waitFor({ timeout: 30_000 });

    assert.ok((await follower.goto(route.href))?.ok());
    await ready(follower);
    await showArtifact(follower);
    await kind(follower, fixture.createdId).waitFor({ timeout: 30_000 });
    await follower.locator('[data-semio-browser-documents="follower"]').waitFor({ timeout: 30_000 });
    assert.ok(await saved(writer).isVisible());
    await writer.close();
    await saved(follower).waitFor({ timeout: 45_000 });
    await addKind(follower);
    await kind(follower, "handle-kind-7").waitFor({ timeout: 20_000 });
    await saved(follower).waitFor({ timeout: 30_000 });
    assert.deepEqual(errors, []);
    console.log("Block 2D: the second tab followed the saved document and took over after the first closed");
  } catch (error) {
    for (const page of [writer, follower]) if (!page.isClosed()) {
      const storage = await page.locator("[data-semio-browser-documents]").getAttribute("data-semio-browser-documents", { timeout: 2_000 }).catch(() => null);
      const text = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
      console.error(JSON.stringify({ url: page.url(), storage, errors, text: text.trim().slice(0, 1000) }));
    }
    throw error;
  } finally { await context.close(); }
} finally { await browser.close(); }
