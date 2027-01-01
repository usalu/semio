import assert from "node:assert/strict";
import { chromium, type Page } from "playwright";
import { installMeshReadProbe } from "./🧪️mesh-read-probe.ts";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browser = await chromium.launch({ channel: process.argv[3] || "chrome", headless: true });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const name = "german-cancel.obj";
const input = Buffer.from("v 0 0 0\nv 2 0 0\nv 0 1 0\nf 1 2 3\n#" + "x".repeat(800_000));
async function scene(page: Page, selector: string) {
  return page.locator(selector).first().evaluate(node => {
    const meshes = node.getAttribute("data-meshes-json"), instances = node.getAttribute("data-instances-json");
    if (meshes === null || instances === null) throw new Error("World scene membership unavailable");
    return { meshes: JSON.parse(meshes), instances: JSON.parse(instances) };
  });
}
async function snapshot(page: Page, world: ReturnType<Page["locator"]>) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await palette.getByRole("combobox").fill("Netz oder Blockdatei exportieren");
  const command = palette.locator("[data-command-item-id$=\".exportSnapshot\"]");
  await command.click({ timeout: 15000 });
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByRole("button", { name: "Ausführen", exact: true }).click();
  const file = await pending, path = await file.path();
  assert.ok(path);
  return JSON.parse(await Bun.file(path).text());
}
try {
  for (const route of ["block3d", "block5d"]) {
    const page = await context.newPage();
    page.setDefaultTimeout(15000);
    page.setDefaultNavigationTimeout(45000);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.addInitScript(installMeshReadProbe, name);
    try {
      const response = await page.goto(new URL(`/${route}/`, origin).href);
      assert.ok(response?.ok());
      const selector = `[data-surface-id="window:${route}-world"]`;
      const world = page.locator(`${selector}:visible`).first();
      await world.locator("canvas").first().waitFor({ timeout: 45000 });
      await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45000 });
      await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45000 });
      await page.getByRole("button", { name: /^(DE|Deutsch \(DE\))$/u }).or(page.getByText("DE", { exact: true })).first().click();
      const tasks = page.getByText("Aufgaben", { exact: true }).first();
      await tasks.waitFor({ timeout: 15000 });
      const before = await scene(page, selector);
      const originalDocument = await snapshot(page, world);
      await tasks.click();
      await page.evaluate(() => { window.__meshReadProbe.armed = true; });
      await world.focus();
      await page.keyboard.press("ControlOrMeta+P");
      const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
      const search = palette.getByRole("combobox");
      await search.fill("Netz importieren");
      const command = palette.locator("[data-command-item-id$=\".openImportMesh\"]");
      await command.waitFor({ state: "visible", timeout: 15000 });
      assert.equal(await command.getAttribute("role"), "option");
      assert.equal(await command.getAttribute("aria-label"), "Netz importieren…");
      const optionId = await command.getAttribute("id");
      assert.ok(optionId, "The import option must have a stable accessible ID");
      await search.focus();
      for (let moves = 0; moves < 12 && await search.getAttribute("aria-activedescendant") !== optionId; moves += 1) {
        await search.press("ArrowDown");
      }
      const activeId = await search.getAttribute("aria-activedescendant");
      assert.equal(activeId, optionId, "Keyboard navigation must select the exact mesh import option");
      const [chooser] = await Promise.all([
        page.waitForEvent("filechooser", { timeout: 20000 }),
        search.press("Enter"),
      ]).catch(async error => {
        const open = await page.getByRole("dialog").locator("button").allTextContents();
        console.log(JSON.stringify({ route, stage: "german-import-activation", activeId, optionId, open, errors }));
        throw error;
      });
      await chooser.setFiles({ name, mimeType: "text/plain", buffer: input });
      await page.waitForFunction(() => window.__meshReadProbe.pending, undefined, { timeout: 10000 }).catch(async error => {
        const probe = await page.evaluate(() => {
          const { armed, count, observed, pending } = window.__meshReadProbe;
          return { armed, count, observed, pending };
        });
        const status = await page.getByRole("alert").allTextContents();
        console.log(JSON.stringify({ route, stage: "german-import-read", probe, status, errors }));
        throw error;
      });
      const row = page.locator("[data-semio-task-manager-lane=\"documentTransfer\"]").filter({ hasText: name });
      const progress = row.locator("[data-semio-task-manager-progress]");
      await progress.waitFor({ state: "visible" });
      assert.ok(Number(await progress.getAttribute("data-semio-task-manager-progress")) > 0);
      const cancel = row.getByRole("button", { name: new RegExp(`${name.replace(".", "\\.")} abbrechen$`) });
      await cancel.focus();
      const path = await cancel.evaluate(button => {
        const probe = window.__meshReadProbe;
        if (probe.pending === "reader") {
          button.addEventListener("click", () => probe.resume?.(), { capture: true, once: true });
        }
        return probe.pending;
      });
      await page.keyboard.press("Enter");
      if (path === "blob") await page.evaluate(() => window.__meshReadProbe.resume?.());
      if (path === "reader") await page.waitForFunction(() => window.__meshReadProbe.nativeAbort, undefined, { timeout: 10000 });
      await row.waitFor({ state: "hidden", timeout: 10000 });
      assert.deepEqual(await scene(page, selector), before);
      assert.deepEqual(await snapshot(page, world), originalDocument);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ route, stage: "german-import-cancel", path, unchangedProjectedScene: true, unchangedDocumentSnapshot: true }));
    } finally { await page.close(); }
  }
} finally { await context.close(); await browser.close(); }
