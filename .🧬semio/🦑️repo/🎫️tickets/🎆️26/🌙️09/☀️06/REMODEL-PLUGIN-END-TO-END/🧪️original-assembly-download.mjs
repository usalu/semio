/** 🏘️ Verifies the authored instanced example download from two different documents. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, destination] = process.argv.slice(2);
assert.ok(origin && destination, "Expected the Pages origin and a ticket output directory");
const out = resolve(destination);
const generated = join(ticket, "🗑️generated");
assert.ok(relative(generated, out) && !relative(generated, out).startsWith(".."));
await mkdir(out, { recursive: true });

const require = createRequire(join(root, "package.json"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = require("@playwright/test");
const { NodeIO } = require("@gltf-transform/core");
const asset = await readFile(join(root, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️components/🏠️two-dwellings-source.glb"));
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true });
const report = { steps: [], errors: [], failure: null };
page.on("pageerror", error => report.errors.push(error.message));
page.on("console", event => { if (event.type() === "error") report.errors.push(event.text()); });

const examples = page.getByRole("combobox", { name: "Example", exact: true });
const exportPanel = page.locator('[id="remodeling.export"]');
const original = page.locator('[id="panel:remodeling.export/remodeling-export.original-assembly"]');

async function downloadExample(context) {
  if (!(await original.isVisible())) await exportPanel.click();
  await expect(original).toContainText("original instanced GLB");
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 90_000 }),
    original.getByRole("button", { name: "Download original", exact: true }).click(),
  ]);
  assert.equal(download.suggestedFilename(), "two-dwellings-original-instanced.glb");
  const file = join(out, context + ".glb");
  await download.saveAs(file);
  const bytes = await readFile(file);
  assert.ok(asset.equals(bytes), "Download matches the checked-in authored source");
  const document = (await new NodeIO().read(file)).getRoot();
  const meshes = document.listMeshes();
  const placements = new Map(meshes.map(mesh => [mesh, 0]));
  for (const node of document.listNodes()) {
    const mesh = node.getMesh();
    if (mesh) placements.set(mesh, placements.get(mesh) + 1);
  }
  assert.deepEqual([...placements.values()].sort((a, b) => a - b), [2, 2, 3, 6]);
  report.steps.push({ context, bytes: bytes.length, meshes: meshes.length, placements: 13 });
}

try {
  await page.goto(origin, { timeout: 120_000 });
  await expect(examples).toBeVisible({ timeout: 120_000 });
  const intro = page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true });
  if (await intro.isVisible()) await intro.click();
  await downloadExample("empty-document");
  await examples.click();
  await page.getByRole("option", { name: "Authored window", exact: true }).click();
  await expect(page.locator('[data-meshes-json*="remodeling-result"]').first()).toBeVisible({ timeout: 90_000 });
  await downloadExample("other-document");
  assert.deepEqual(report.errors, []);
  console.log(JSON.stringify(report.steps));
} catch (error) {
  report.failure = error.message;
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
