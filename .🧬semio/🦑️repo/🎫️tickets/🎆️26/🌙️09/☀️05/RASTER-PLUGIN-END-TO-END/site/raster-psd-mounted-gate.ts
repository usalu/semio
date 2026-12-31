import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { chromium, type Page } from "playwright";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { browserArgs, composite, readDownload } from "../🔬️raster-check-driver.ts";
import { boot, pixels } from "./raster-archive-gate.ts";
import fixture from "../psd-mounted-acceptance.json";

const ticket = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const generated = resolve(ticket, "🗑️generated");
const input = resolve(generated, "psd-mounted-acceptance.psd");
const output = resolve(generated, "psd-mounted-export.psd");
const timeout = 180_000;
const run = promisify(execFile);

type Layer = { id: string; name: string; visible?: boolean; imageKey?: string; mask?: unknown; children?: Layer[] };

async function openPsd(page: Page, name: string, bytes: Buffer): Promise<void> {
  const pending = page.waitForEvent("filechooser", { timeout: 15_000 });
  await page.keyboard.press("ControlOrMeta+O");
  const chooser = await pending.catch(() => { throw new Error("PSD integration missing: normal Open did not open a file chooser"); });
  const accept = await chooser.element().getAttribute("accept");
  assert.ok(!accept || /\.psd|image\/vnd\.adobe\.photoshop|image\/\*|\*\/\*/iu.test(accept), `PSD integration missing: normal Open excludes .psd (${accept})`);
  await chooser.setFiles({ name, mimeType: "image/vnd.adobe.photoshop", buffer: bytes });
  await page.waitForFunction(({ selector, group, layer, base }) => {
    const visit = (rows: Layer[]): Layer[] => rows.flatMap(row => [row, ...visit(row.children ?? [])]);
    const surfaces = [...document.querySelectorAll(selector)];
    return surfaces.some(surface => {
      const all = visit(JSON.parse(surface.getAttribute("data-layers-json") ?? "[]"));
      return [group, layer, base].every(name => all.some(row => row.name === name));
    });
  }, { selector: composite, group: fixture.group, layer: fixture.layer.name, base: fixture.base.name }, { timeout, polling: 250 }).catch(async cause => {
    const notices = await page.locator("[data-notice-code],[role=alert]").allTextContents();
    throw new Error(`PSD integration missing or failed: normal Open did not publish the named layers; notices: ${JSON.stringify(notices)}`, { cause });
  });
}

async function stack(page: Page): Promise<Layer[]> {
  const surfaces = await page.locator(composite).evaluateAll(nodes => nodes.map(node => JSON.parse(node.getAttribute("data-layers-json") ?? "[]") as Layer[]));
  const rows = surfaces.find(rows => rows.some(row => row.name === fixture.group) && rows.some(row => row.name === fixture.base.name));
  assert.ok(rows, "An adopted Raster surface must expose the imported PSD tree");
  return rows;
}

function layerTree(rows: Layer[]): { group: Layer; layer: Layer; base: Layer } {
  const group = rows.find(row => row.name === fixture.group);
  const base = rows.find(row => row.name === fixture.base.name);
  assert.ok(group && base, "PSD must publish the base and group as siblings");
  const layer = group.children?.find(row => row.name === fixture.layer.name);
  assert.ok(layer, "The masked layer must remain inside the group");
  assert.ok(rows.indexOf(base) < rows.indexOf(group), "The base must remain below the group");
  assert.ok(layer.mask && layer.imageKey && base.imageKey, "Both pixel sources and the editable mask must survive");
  return { group, layer, base };
}

async function checkPixels(page: Page, expected: number[]): Promise<void> {
  const actual = await pixels(page);
  assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [fixture.width, fixture.height, 4]);
  assert.deepEqual([...actual.data], expected, "Rendered PNG export must match the independent fixture pixels");
}

async function hideLayer(page: Page, group: Layer, layer: Layer): Promise<void> {
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const row = page.locator(`[role="treeitem"][id$=${JSON.stringify(layer.id)}]`).filter({ visible: true }).first();
  if (!await row.isVisible()) await artifact.press("Enter");
  const groupRow = page.locator(`[role="treeitem"][id$=${JSON.stringify(group.id)}]`).filter({ visible: true }).first();
  if (!await row.isVisible() && await groupRow.getAttribute("aria-expanded") === "false") await groupRow.press("ArrowRight");
  await row.waitFor({ timeout });
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  const toggle = page.locator('[id$=".visible.input"]:visible').first();
  await toggle.waitFor({ timeout });
  assert.equal(await toggle.getAttribute("aria-pressed"), "true");
  await toggle.focus();
  await page.keyboard.press("Space");
  await page.waitForFunction(({ selector, id }) => {
    const visit = (rows: Layer[]): Layer[] => rows.flatMap(row => [row, ...visit(row.children ?? [])]);
    return [...document.querySelectorAll(selector)].some(surface => visit(JSON.parse(surface.getAttribute("data-layers-json") ?? "[]")).some(row => row.id === id && row.visible === false));
  }, { selector: composite, id: layer.id }, { timeout, polling: 250 });
}

async function exportPsd(page: Page): Promise<Buffer> {
  await page.locator("[role=menubar] button").filter({ hasText: /^File$/ }).first().click();
  const item = page.getByRole("menu").getByRole("menuitem", { name: /\bExport (?:Photoshop|PSD)\b/iu }).first();
  assert.ok(await item.isVisible(), "PSD integration missing: File menu has no Export Photoshop/PSD command");
  const pending = page.waitForEvent("download", { timeout });
  await item.click();
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  const staged = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: 15_000 }).then(() => true, () => false)]);
  if (staged) await execute.click();
  const file = await pending;
  assert.match(file.suggestedFilename(), /\.psd$/iu);
  return readDownload(file);
}

/** 🥞 Exercises the normal shell Open and Raster PSD download through their mounted owners. */
export async function verifyRasterPsdMounted(folder: string): Promise<void> {
  const bytes = await readFile(input).catch(() => { throw new Error("Generate the fixture with psd-mounted-input.py before running the browser gate"); });
  await mkdir(generated, { recursive: true });
  const { server, origin } = await serveStaticSite(resolve(folder));
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    browser = await chromium.launch({ headless: true, args: browserArgs });
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
    const errors: string[] = [];
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await boot(page, origin);
    await openPsd(page, "psd-mounted-acceptance.psd", bytes);
    const tree = layerTree(await stack(page));
    assert.notEqual(tree.layer.visible, false);
    await checkPixels(page, fixture.initialRgba);
    await hideLayer(page, tree.group, tree.layer);
    const edited = layerTree(await stack(page));
    assert.equal(edited.layer.visible, false);
    await checkPixels(page, fixture.editedRgba);
    const download = await exportPsd(page);
    await writeFile(output, download);
    await run("repo", ["tools", "exec", "--light", "python", "--", resolve(ticket, "psd-mounted-decode.py"), output, "--edited"], { cwd: resolve(ticket, "../../../../../../.."), timeout });
    const reopened = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
    try {
      const second = await reopened.newPage();
      second.on("pageerror", error => errors.push(error.message));
      await boot(second, origin);
      await openPsd(second, "psd-mounted-export.psd", download);
      assert.equal(layerTree(await stack(second)).layer.visible, false);
      await checkPixels(second, fixture.editedRgba);
    } finally { await reopened.close(); }
    assert.deepEqual(errors, [], "The mounted PSD journey must not raise page errors");
    await context.close();
  } finally {
    await browser?.close();
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  assert.equal(process.argv.length, 3, "Provide the absolute path to a packed Raster site");
  await verifyRasterPsdMounted(process.argv[2]!);
  console.log("Passed mounted PSD Open, edit, export, independent decode and reopen");
}
