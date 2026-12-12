import { expect, observeProcessPluginDelivery } from "../../☀️15/DEV-PROCESS-REACT-E2E/browser-tooling";
import catalogs from "../../../../../../../✏️s/🔌️plugins/🏭️process/🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json";
import { readGeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";
import { buildPlaygroundSession } from "@semio-tech/plugin-registry/playground/session";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import type { Locator } from "playwright";

async function expectWorkpiece(mesh: Locator) {
  await expect(mesh).toBeVisible({ timeout: 90000 });
  await expect(mesh.locator("canvas").first()).toBeVisible({ timeout: 30000 });
  await expect.poll(async () => {
    const meshes = JSON.parse((await mesh.getAttribute("data-meshes-json")) ?? "[]");
    return meshes.some((row: { data?: { positions?: number[]; indices?: number[] } }) =>
      (row.data?.positions?.length ?? 0) > 0 && (row.data?.indices?.length ?? 0) > 0);
  }, { timeout: 30000 }).toBe(true);
}

const target = new URL(process.argv.find(value => /^https?:\/\//u.test(value)) ?? "http://127.0.0.1:6322/");
const downloadsPath = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(downloadsPath, { recursive: true });
const browser = await launchBrowserV1({ downloadsPath });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
  page.setDefaultTimeout(30000);
  const errors: string[] = [];
  const failures: string[] = [];
  const delivered = observeProcessPluginDelivery(page.context(), target);
  page.on("pageerror", error => errors.push(error.message));
  if (process.argv.includes("--archive")) page.on("console", message => console.log(`console ${message.type()}: ${message.text()}`));
  page.on("requestfailed", request => failures.push(`${request.url()}: ${request.failure()?.errorText}`));
  page.on("response", response => { if (response.status() >= 400) failures.push(`${response.status()}: ${response.url()}`); });
  if (process.argv.includes("--workshop")) page.on("response", response => { if (/bridge\.js|\.wasm(?:\?|$)/u.test(response.url())) console.log(`workshop network ${Date.now()}: ${response.status()} ${response.url()}`); });
  const editor = new URL(target); editor.searchParams.set("example", "demo"); editor.searchParams.set("role", "editor");
  await page.goto(editor.href);
  const drill = page.getByText("Drill Dowel Hole", { exact: true });
  if (!(await drill.isVisible())) await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await drill.click({ timeout: 90000 });
  await expect(page.locator('[data-tree-window-key="process3d-play-document.stock"]').getByRole("treeitem").first()).toBeVisible();
  const radius = page.getByRole("spinbutton", { name: "Radius", exact: true });
  if (!(await radius.isVisible())) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await expect(radius).toBeVisible();
  const initial = await radius.inputValue();
  const surface = page.locator('[data-surface-window-kind-id="process-workpiece"]:visible');
  const mesh = surface.locator("[data-meshes-json]");
  await expectWorkpiece(mesh);
  const originalMesh = await mesh.getAttribute("data-meshes-json");
  await radius.fill(String(Number(initial) * 1.25));
  await radius.press("Tab");
  await expect.poll(() => mesh.getAttribute("data-meshes-json"), { timeout: 30000 }).not.toBe(originalMesh);
  await radius.fill(initial);
  await radius.press("Tab");
  await expect.poll(() => mesh.getAttribute("data-meshes-json"), { timeout: 30000 }).toBe(originalMesh);
  console.log(`automatically delivered bridges: ${delivered().join(", ")}`);
  const plugins = buildPlaygroundSession("process3d", readGeneratedCatalogProjection("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated")).plugins;
  for (const plugin of plugins) {
    const response = await page.request.get(new URL(plugin.moduleUrl, target).href);
    expect(response.status()).toBe(200);
    console.log(`bridge ${plugin.pluginId}: HTTP ${response.status()}`);
  }
  console.log(`editor radius ${initial}: edit and restore changed and restored mesh`);
  if (process.argv.includes("--workshop")) {
    for (const { catalogId: catalog, machineIds } of catalogs.filter(row => !process.argv.includes("--robotic") || row.catalogId === "robotic")) {
      const workshopPage = await browser.newPage({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
      workshopPage.setDefaultTimeout(30000);
      const workshopDelivered = observeProcessPluginDelivery(workshopPage.context(), target);
      workshopPage.on("pageerror", error => errors.push(error.message));
      workshopPage.on("requestfailed", request => failures.push(`${request.url()}: ${request.failure()?.errorText}`));
      workshopPage.on("response", response => { if (response.status() >= 400) failures.push(`${response.status()}: ${response.url()}`); });
      try {
        await workshopPage.goto(editor.href);
        const workshop = workshopPage.getByRole("tab", { name: /^Workshop$/i }).or(workshopPage.getByRole("button", { name: /^Workshop$/i })).filter({ visible: true }).first();
        if (!(await workshop.isVisible())) await workshopPage.getByRole("button", { name: "Artifact", exact: true }).click();
        await workshop.click();
        const treeRow = (key: string) => workshopPage.locator(`[id$="/${key}"]`);
        await expect(treeRow("machine:saw")).toBeVisible({ timeout: 90000 });
        const catalogLabel = catalog[0]!.toUpperCase() + catalog.slice(1);
        const section = treeRow(`process3d-play-workshop.catalog.${catalog}`);
        const available = workshopPage.locator(`[role="treeitem"][id*="/process3d-workshop.catalog.${catalog}."]:visible`).first();
        if (!(await available.isVisible())) await section.getByText(catalogLabel, { exact: true }).click();
        await expect(available).toBeVisible();
        const machine = (await available.getAttribute("id"))!.split(".").at(-1)!;
        expect(machineIds).toContain(machine);
        await treeRow(`process3d-workshop.catalog.${catalog}.${machine}`).locator('[data-slot="tree-label"]').click();
        await expect(treeRow(`machine:${machine}`)).toBeVisible();
        console.log(`workshop ${catalog}: ${machine} installed`);
        console.log(`automatically delivered ${catalog} bridges: ${workshopDelivered().join(", ")}`);
      } finally { await workshopPage.close(); }
    }
  }
  if (process.argv.includes("--archive")) {
  await radius.fill(String(Number(initial) * 1.25));
  await radius.press("Tab");
  await expect.poll(() => mesh.getAttribute("data-meshes-json"), { timeout: 30000 }).not.toBe(originalMesh);
  const instance = await surface.getAttribute("data-surface-session-instance-id");
  const palette = async (label: string, command: string) => {
    await page.keyboard.press("Escape");
    await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
    await page.keyboard.press("ControlOrMeta+p");
    await page.locator('[role="dialog"] [data-slot="command-input"]').first().fill(label);
    await page.locator(`[data-command-item-id$="${command}"]`).first().click();
  };
  const pendingDownload = page.waitForEvent("download", { timeout: 30000 });
  void pendingDownload.catch(() => {});
  await palette("Export Document", "editor.exportArtifactDocument");
  console.log("export command clicked");
  const archive = await pendingDownload.catch(async error => { console.log(`export diagnostic: ${(await page.locator("body").innerText()).slice(-8000)}`); throw error; });
  const archiveBytes = await Bun.file(await archive.path()).bytes();
  expect(archiveBytes.length).toBeGreaterThan(0);
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), palette("Import Document", "editor.importArtifactDocument")]);
  await chooser.setFiles({ name: archive.suggestedFilename(), mimeType: "application/octet-stream", buffer: Buffer.from(archiveBytes) });
  await expect(surface.and(page.locator(`[data-surface-session-instance-id]:not([data-surface-session-instance-id="${instance}"])`))).toBeVisible({ timeout: 90000 });
  const reopenedDrill = page.getByText("Drill Dowel Hole", { exact: true }).filter({ visible: true });
  if (!(await reopenedDrill.first().isVisible())) {
    const artifact = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
    await artifact.click();
  }
  await reopenedDrill.first().click();
  const reopenedRadius = page.getByRole("spinbutton", { name: "Radius", exact: true }).filter({ visible: true });
  if (!(await reopenedRadius.isVisible())) await page.getByRole("tab", { name: /^(Inspection|Inspector)$/i }).or(page.getByRole("button", { name: /^(Inspection|Inspector)$/i })).filter({ visible: true }).first().click();
  await expect.poll(async () => Number(await reopenedRadius.inputValue())).toBeCloseTo(Number(initial) * 1.25, 8);
  console.log(`archive exported and reopened: ${archiveBytes.length} bytes`);
  }
  const catalogue = page.getByRole("tab", { name: "Catalogue", exact: true }).or(page.getByRole("button", { name: "Catalogue", exact: true })).filter({ visible: true }).first();
  if (!(await catalogue.isVisible())) await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await catalogue.click();
  const stockCatalogue = page.locator('[id$="/process3d-play-catalogue.stock"]');
  const stockBox = page.locator('[id$="/process3d-catalogue.stock-box"]');
  if (!(await stockBox.isVisible())) await stockCatalogue.getByText("Stock", { exact: true }).click();
  await expect(stockBox).toBeVisible();
  console.log("artifact stock, timeline, inspection and stock catalogue visible");
  const viewer = new URL(target); viewer.searchParams.set("example", "demo"); viewer.searchParams.set("role", "viewer");
  await page.goto(viewer.href);
  await expect(page.getByRole("button", { name: "Viewer", exact: true })).toHaveAttribute("aria-pressed", "true", { timeout: 90000 });
  await expectWorkpiece(page.locator('[data-surface-window-kind-id="process-workpiece-view"]:visible [data-meshes-json]'));
  await expect(page.getByRole("spinbutton")).toHaveCount(0);
  console.log(`viewer visible, editable spinbuttons: ${await page.getByRole("spinbutton").count()}`);
  expect(errors).toEqual([]);
  expect(failures).toEqual([]);
} finally {
  await browser.close();
}
