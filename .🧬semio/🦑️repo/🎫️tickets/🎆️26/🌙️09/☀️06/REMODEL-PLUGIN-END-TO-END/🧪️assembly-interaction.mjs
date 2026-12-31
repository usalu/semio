/** 🏘️ Verifies actual shared geometry in Model and through a portable document backup. */
import assert from "node:assert/strict";
import { focusedBrowserCoreV1, focusedFileSha256V1 } from "./🧪️remodel-live-journey/📜️focused-browser-auth.mjs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, output] = process.argv.slice(2);
const generated = join(ticket, "🗑️generated");
const out = resolve(output ?? join(generated, "52-assembly-browser"));
const child = relative(generated, out);
if (!origin || !child || child.startsWith("..")) throw Error("Pass the site origin and an output path inside the ticket generated folder");
await mkdir(out, { recursive: true });

const vectors = JSON.parse(await readFile(join(root, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🧪️tests/🧫️picker/🔣️.json"), "utf8"));
const vector = vectors.components.find(item => item.id === "authored-two-dwellings");
const counts = Object.fromEntries(Object.entries(vector.instances).map(([id, count]) => ["remodeling-component:" + id, count]));
const ids = Object.keys(counts).sort();
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = await import("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report = { origin, browser: "chromium", steps: [], errors: [] };

async function open() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true });
  page.on("pageerror", error => report.errors.push(error.message));
  await page.goto(origin);
  await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120_000 });
  const welcome = page.locator("[data-semio-sample-offer]");
  if (await welcome.isVisible()) await welcome.getByRole("button", { name: "Close", exact: true }).click();
  return page;
}

async function scene(panel, components) {
  const world = panel.locator("[data-instances-json][data-meshes-json]").first();
  await expect(world).toBeVisible({ timeout: 90_000 });
  await expect.poll(() => world.evaluate(host => {
    const nodes = JSON.parse(host.getAttribute("data-instances-json"));
    const meshes = JSON.parse(host.getAttribute("data-meshes-json"));
    const occurrences = nodes.filter(node => node.id?.startsWith("remodeling-instance:"));
    return {
      meshes: meshes.map(mesh => mesh.id).filter(id => id?.startsWith("remodeling-component:")).sort(),
      occurrences: occurrences.reduce((counts, node) => ({ ...counts, [node.meshId]: (counts[node.meshId] ?? 0) + 1 }), {}),
      identified: new Set(occurrences.map(node => node.id)).size,
      reconstructed: nodes.some(node => node.meshId === "remodeling-result")
    };
  }), { timeout: 30_000 }).toEqual(components ? {
    meshes: ids, occurrences: counts, identified: Object.values(counts).reduce((a, b) => a + b, 0), reconstructed: false
  } : { meshes: [], occurrences: {}, identified: 0, reconstructed: true });
}

async function geometry(panel, suffix, components) {
  const mode = panel.locator('[id$="/' + suffix + '"]').filter({ visible: true }).first();
  if (!(await mode.isVisible())) await panel.getByRole("button", { name: /^Window Options/ }).click();
  const labelled = panel.getByRole("combobox", { name: "Geometry", exact: true });
  const select = await labelled.isVisible() ? labelled : mode;
  const choose = async (option, value) => {
    if (await select.evaluate(node => node instanceof HTMLSelectElement)) await select.selectOption(value);
    else {
      await select.click();
      await panel.page().getByRole("option", { name: option, exact: true }).click();
    }
  };
  await choose(components ? "Reusable components" : "Reconstruction", components ? "geometry:components" : "geometry:reconstruction");
  await scene(panel, components);
}

async function pickOccurrence(panel, labelId) {
  const world = panel.locator("[data-instances-json][data-meshes-json]").first();
  const canvas = world.locator("canvas").first();
  const note = panel.locator(`[id$="${labelId}"]`);
  await expect(canvas).toBeVisible({ timeout: 30_000 });
  await expect(note).toHaveCount(0);
  const area = await canvas.boundingBox();
  assert.ok(area);
  const row = [0.5, 0.4, 0.6, 0.3, 0.7];
  const column = [0.5, 0.38, 0.62, 0.25, 0.75];
  for (const y of row) {
    for (const x of column) {
      try {
        await canvas.click({ position: { x: area.width * x, y: area.height * y }, timeout: 1500 });
        await note.waitFor({ state: "visible", timeout: 1200 });
      } catch (error) {
        if (error.name === "TimeoutError") continue;
        throw error;
      }
      const selected = await world.evaluate(host => JSON.parse(host.getAttribute("data-instances-json")).filter(node => node.selected && node.id?.startsWith("remodeling-instance:")));
      assert.equal(selected.length, 1, JSON.stringify(selected));
      assert.ok(ids.includes(selected[0].meshId));
      const id = selected[0].id.slice("remodeling-instance:".length);
      assert.ok((await note.innerText()).startsWith(`Occurrence: ${id} — Component: `));
      return selected[0].id;
    }
  }
  assert.fail("Clicking visible assembly geometry did not select a component occurrence");
}

try {
  report.core = await focusedBrowserCoreV1(browser, origin);
  const editor = await open();
  await editor.locator('[id="playground.navbar.fixture"]').click();
  const example = editor.getByRole("listbox").getByRole("option", { name: /^Authored two dwellings/ });
  const label = await example.innerText();
  await example.click();
  const model = editor.locator('[id="framework.window.remodelingMain"]');
  await scene(model, true);
  assert.equal(label.trim(), vector.labels.en);
  const editorSelection = await pickOccurrence(model, "remodeling-model.occurrence");
  report.steps.push("Editor picked and highlighted " + editorSelection);
  await geometry(model, "remodeling-measure-geometry", false);
  const editorInspection = model.locator('[id$="remodeling-model.occurrence"]');
  await expect(editorInspection).toHaveCount(0);
  await geometry(model, "remodeling-measure-geometry", true);
  await expect(editorInspection).toContainText(editorSelection.slice("remodeling-instance:".length));
  report.steps.push("Editor shares four definitions across thirteen occurrences and switches geometry independently");

  await editor.locator('[id="remodeling.export"]').first().click();
  const assemblyExport = editor.locator('[id="panel:remodeling.export/remodeling-export.assembly-glb"]');
  await expect(assemblyExport).toContainText("Current component assembly");
  const [glbDownload] = await Promise.all([
    editor.waitForEvent("download", { timeout: 120_000 }),
    assemblyExport.getByRole("button", { name: "Export assembly", exact: true }).click(),
  ]);
  assert.equal(glbDownload.suggestedFilename(), "remodeling.glb");
  assert.equal(await glbDownload.failure(), null);
  const glbPath = join(out, "current-assembly.glb");
  await glbDownload.saveAs(glbPath);
  report.glbSha256 = await focusedFileSha256V1(glbPath);
  const glbBytes = await readFile(glbPath);
  assert.equal(glbBytes.toString("ascii", 0, 4), "glTF");
  assert.equal(glbBytes.readUInt32LE(4), 2);
  assert.equal(glbBytes.readUInt32LE(8), glbBytes.length);
  const jsonLength = glbBytes.readUInt32LE(12);
  assert.equal(glbBytes.toString("ascii", 16, 20), "JSON");
  const glbJson = JSON.parse(glbBytes.toString("utf8", 20, 20 + jsonLength).trim());
  const occurrences = glbJson.nodes.filter(node => Number.isInteger(node.mesh));
  assert.equal(occurrences.length, 13);
  assert.equal(glbJson.meshes.length, 4);
  const { NodeIO } = await import("@gltf-transform/core");
  const parsed = (await new NodeIO().read(glbPath)).getRoot();
  assert.equal(parsed.listNodes().filter(node => node.getMesh()).length, 13);
  assert.equal(parsed.listMeshes().length, 4);
  report.steps.push("Editor exported current assembly as GLB with four definitions and thirteen occurrences");
  await editor.locator('[id="remodeling.export"]').first().click();

  const download = editor.getByRole("button", { name: "Download backup", exact: true }).first();
  await expect(download).toBeVisible({ timeout: 120_000 });
  const [file] = await Promise.all([editor.waitForEvent("download", { timeout: 120_000 }), download.click()]);
  const backup = join(out, basename(file.suggestedFilename()));
  await file.saveAs(backup);
  assert.equal(await file.failure(), null);
  report.backup = basename(backup); report.backupSha256 = await focusedFileSha256V1(backup);
  await editor.close();

  const reopened = await open();
  await reopened.locator('[id="ui.menuBar.file"]').click();
  const [chooser] = await Promise.all([reopened.waitForEvent("filechooser"), reopened.locator('[id$=".importArtifactDocument"]').click()]);
  await chooser.setFiles(backup);
  await scene(reopened.locator('[id="framework.window.remodelingMain"]'), true);
  const viewer = reopened.getByRole("button", { name: "Viewer", exact: true });
  await viewer.click();
  await expect(viewer).toHaveAttribute("aria-pressed", "true");
  const panel = reopened.getByRole("tabpanel", { name: "Model", exact: true });
  await scene(panel, true);
  const viewerSelection = await pickOccurrence(panel, "remodeling-view-model.occurrence");
  report.steps.push("Viewer picked and highlighted " + viewerSelection);
  const viewerInspection = panel.locator('[id$="remodeling-view-model.occurrence"]');
  await geometry(panel, "remodeling-view-geometry", false);
  await expect(viewerInspection).toHaveCount(0);
  await geometry(panel, "remodeling-view-geometry", true);
  await expect(viewerInspection).toContainText(viewerSelection.slice("remodeling-instance:".length));
  const backToEditor = reopened.getByRole("button", { name: "Editor", exact: true });
  await backToEditor.click();
  await expect(backToEditor).toHaveAttribute("aria-pressed", "true");
  await scene(reopened.locator('[id="framework.window.remodelingMain"]'), true);
  report.steps.push("A portable backup reopened the same shared assembly in a fresh Editor and Viewer");
  assert.deepEqual(report.errors, []);
} catch (error) {
  report.failure = String(error);
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2));
  await browser.close();
}
