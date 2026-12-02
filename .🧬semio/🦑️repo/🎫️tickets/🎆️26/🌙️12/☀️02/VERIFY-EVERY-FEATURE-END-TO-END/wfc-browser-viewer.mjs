import assert from "node:assert/strict";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
origin.searchParams.set("role", "viewer");
origin.searchParams.set("example", "two-room-corridor");
const browser = await chromium.launch(chromiumWebGpu);
try {
  const context = await browser.newContext({ locale: "en-US" });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  await page.goto(origin.href, { waitUntil: "domcontentloaded" });
  const intro = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  const preview = page.getByRole("tabpanel", { name: "Preview", exact: true }).filter({ visible: true });
  await preview.or(intro).first().waitFor({ state: "visible", timeout: 180000 });
  if (await intro.isVisible()) await intro.click();
  const status = page.getByText(/^(No current result\. Run Fill in the editor\.|Showing authored pins\. No current solve is available\.)$/u);
  try {
    await status.waitFor({ state: "visible", timeout: 30000 });
  } catch (error) {
    console.error(JSON.stringify({ text: await page.locator("body").innerText(), errors }));
    throw error;
  }
  const caption = await status.innerText();
  assert.match(caption, /^(No current result\. Run Fill in the editor\.|Showing authored pins\. No current solve is available\.)$/u);
  const graph = page.getByRole("tabpanel", { name: "Graph", exact: true });
  assert.equal(await graph.count(), 0);
  const roles = page.locator('[id="playground.navbar.roles"]');
  const editor = roles.locator('[data-role="editor"]');
  const viewer = roles.locator('[data-role="viewer"]');
  assert.equal(await viewer.getAttribute("aria-pressed"), "true");
  await editor.click();
  await graph.waitFor({ state: "visible", timeout: 60000 });
  assert.equal(await editor.getAttribute("aria-pressed"), "true");
  await viewer.click();
  await status.waitFor({ state: "visible", timeout: 60000 });
  await graph.waitFor({ state: "detached", timeout: 20000 });
  assert.equal(await status.innerText(), caption);
  assert.equal(await viewer.getAttribute("aria-pressed"), "true");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ caption, example: "two-room-corridor", roles: ["viewer", "editor", "viewer"] }));
} finally {
  await browser.close();
}
