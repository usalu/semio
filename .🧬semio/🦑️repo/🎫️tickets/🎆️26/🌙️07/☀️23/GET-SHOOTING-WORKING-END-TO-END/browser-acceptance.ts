import { shotPreviewSelector as previewSelector, snapshotJsonAction, waitForShotPreview } from "./browser-shot-contract.ts";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type BrowserContext, type Page } from "playwright";
import { basename, join } from "node:path";
import { mkdir, readFile, stat } from "node:fs/promises";
import { strict as assert } from "node:assert";
import { verifyArchivedBridge } from "./portable-bridge-check.ts";

const [url, model, route] = process.argv.slice(2);
const releaseBaseline = model === "--release-baseline";
const baseline = model === "--baseline" || releaseBaseline;
const byteFile = route === "--byte-file";
if (!url || !model || (route && (!byteFile || baseline))) throw new Error("Usage: browser-acceptance.ts <base-url> <model.glb | --baseline | --release-baseline> [--byte-file]");
if (!baseline) assert.equal((await stat(model)).size, byteFile ? 367772 : 86112, `Expected the ${byteFile ? "Bridge byte-file" : "Forest inline"} fixture`);
const out = join(import.meta.dir, "🗑️generated", "browser-acceptance", releaseBaseline ? "release" : baseline ? "baseline" : byteFile ? "bridge" : "forest");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const worldSelector = "[data-world-geometry-revision][data-viewport-camera-json]";
const siteOrigin = new URL(url).origin;
const outsideOrigins = new Set<string>();

function observeLocalRequests(context: BrowserContext) {
  context.on("request", (request) => {
    const target = new URL(request.url());
    if ((target.protocol === "http:" || target.protocol === "https:") && target.origin !== siteOrigin) {
      outsideOrigins.add(target.origin);
    }
  });
}

function iconMeasure(page: Page, measure: "shape" | "format") {
  const name = measure === "shape" ? "Shape" : "Format";
  return page.getByRole("combobox", { name, exact: true }).and(page.locator(`[id="shooting-icon/shooting.measure.${measure}"]`));
}

async function openIconOptions(page: Page) {
  const expand = page.locator('[id="framework.window.shootingIcon.measures.unfold"]');
  if (!await iconMeasure(page, "shape").isVisible()) await expand.click();
  await iconMeasure(page, "shape").waitFor({ state: "visible", timeout: 30000 });
}

async function chooseIconMeasure(page: Page, measure: "shape" | "format", label: string) {
  const control = iconMeasure(page, measure);
  await control.click();
  await page.getByRole("option", { name: label, exact: true }).click();
  await control.filter({ hasText: label }).waitFor({ state: "visible", timeout: 30000 });
}

async function exportSvg(page: Page, name: string) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const download = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const path = join(out, name);
  await (await download).saveAs(path);
  const source = await readFile(path, "utf8");
  const parsed = await page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    const geometry = [...doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect")];
    const coordinates = ["d", "points", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "width", "height", "transform"];
    return {
      root: doc.documentElement.localName,
      error: !!doc.querySelector("parsererror"),
      geometry: geometry.length,
      coordinates: geometry.map(element => [element.localName, ...coordinates.map(name => element.getAttribute(name))]),
      appearance: [...doc.querySelectorAll("g,path,polygon,polyline,line,circle,ellipse,rect")].map(element => [element.localName, ...["fill", "fill-opacity", "stroke", "stroke-width", "opacity", "style"].map(name => element.getAttribute(name))]),
    };
  }, source);
  assert.equal(parsed.root, "svg");
  assert(!parsed.error);
  assert(parsed.geometry > 0);
  return parsed;
}

const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
observeLocalRequests(page.context());
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
try {
  const baseModelPath = encodeURI("/🌱️metabolism/🧱️bases/⬛️plain-shape/🧊️base.glb");
  const modelResponse = releaseBaseline
    ? page.waitForResponse(resource => new URL(resource.url()).pathname.endsWith(baseModelPath), { timeout: 120000 })
    : null;
  const [response, baseModel] = await Promise.all([page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }), modelResponse]);
  assert(response?.ok(), `Page HTTP ${response?.status()}`);
  if (baseModel !== null) {
    assert(baseModel.ok(), `Default model HTTP ${baseModel.status()}`);
    const glb = await baseModel.body();
    assert.equal(glb.toString("ascii", 0, 4), "glTF");
    assert.equal(glb.readUInt32LE(4), 2);
    assert.equal(glb.readUInt32LE(8), glb.length);
  }
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ state: "visible", timeout: 120000 });
  const canvas = page.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 120000 });
  await waitForShotPreview(page);
  const before = await canvas.screenshot();
  const defaultGeometry = baseline ? null : (await exportSvg(page, "before-import.svg")).coordinates;
  if (!baseline) {
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
    await page.getByText("Import 3D model…", { exact: true }).click();
    await (await chooser).setFiles(model);
    const stem = basename(model).replace(/\.glb$/i, "");
    await page.getByRole("button", { name: "Artifact", exact: true }).click();
    await page.waitForFunction(({ stem }) => {
      const text = document.body.innerText;
      if (/request.{0,40}(large|size|limit)|too large|exceeds.{0,30}(size|limit)/i.test(text)) throw new Error(`Import rejected: ${text.slice(-1200)}`);
      return text.includes(stem);
    }, { stem }, { timeout: 30000 });
    if (byteFile) await page.waitForFunction(selector => {
      return [...document.querySelectorAll(selector)].some(surface => surface.getAttribute("data-meshes-json")?.includes("semio-blob:"));
    }, worldSelector, { timeout: 30000 });
    const deadline = Date.now() + 30000;
    let after = before;
    while (before.equals(after) && Date.now() < deadline) after = await canvas.screenshot();
    assert(!before.equals(after), "Scene canvas did not visibly change after import");
    await page.screenshot({ path: join(out, "import.png") });
  } else {
    await page.getByRole("button", { name: "Artifact", exact: true }).click();
  }
  const { coordinates, ...parsed } = await exportSvg(page, "shot.svg");
  if (defaultGeometry !== null) assert.notDeepEqual(coordinates, defaultGeometry, "Imported model did not change SVG geometry");
  if (releaseBaseline) {
    await page.getByRole("button", { name: "Inspection", exact: true }).click();
    const style = page.getByRole("combobox", { name: "Style preset", exact: true });
    await style.waitFor({ state: "visible", timeout: 30000 });
    const chooseStyle = async (label: string) => {
      const before = await page.locator(previewSelector).first().evaluate(async element => {
        const image = element as HTMLImageElement; await image.decode(); return image.src;
      });
      const selected = style.filter({ hasText: label });
      const changed = !await selected.isVisible();
      await style.click();
      await page.getByRole("option", { name: label, exact: true }).click();
      await selected.waitFor({ state: "visible", timeout: 30000 });
      if (changed) await page.waitForFunction(({ selector, before }) => {
        const image = document.querySelector<HTMLImageElement>(selector);
        return !!image && image.src !== before && image.complete && image.naturalWidth > 0;
      }, { selector: previewSelector, before }, { timeout: 30000 });
    };
    await chooseStyle("Line drawing");
    const line = await exportSvg(page, "style-line.svg");
    await chooseStyle("Shaded");
    const shaded = await exportSvg(page, "style-shaded.svg");
    assert.notDeepEqual(shaded.appearance, line.appearance, "Drawing style did not change SVG geometry appearance");
    console.log(JSON.stringify({ drawingStyle: "pass", presets: ["Line drawing", "Shaded"] }));
  }
  if (baseline) {
    const priorPreview = releaseBaseline ? await page.locator(previewSelector).first().evaluate(async element => {
      if (!(element instanceof HTMLImageElement)) throw new Error("Expected the shot preview image");
      await element.decode();
      return element.src;
    }) : null;
    await openIconOptions(page);
    await chooseIconMeasure(page, "shape", "Ellipse");
    if (priorPreview !== null) await page.waitForFunction(({ selector, prior }) => {
      const image = document.querySelector<HTMLImageElement>(selector);
      return image?.src !== prior && image?.complete && image.naturalWidth > 0;
    }, { selector: previewSelector, prior: priorPreview }, { timeout: 30000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const ellipseDownload = page.waitForEvent("download", { timeout: 30000 });
    await page.getByText("Export Active Shot", { exact: true }).click();
    const ellipsePath = join(out, "ellipse.svg"); await (await ellipseDownload).saveAs(ellipsePath);
    const ellipse = await readFile(ellipsePath, "utf8");
    assert.notEqual(ellipse, await readFile(join(out, "shot.svg"), "utf8"), "Changing shape did not change SVG output");
    assert(/<ellipse\b/i.test(ellipse), "Ellipse output has no ellipse geometry");
  }
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pdfDownload = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot as PDF", { exact: true }).click();
  const pdfPath = join(out, "shot.pdf"); await (await pdfDownload).saveAs(pdfPath);
  const pdf = await readFile(pdfPath); assert(pdf.length > 100); assert(pdf.subarray(0, 5).equals(Buffer.from("%PDF-")));
  await openIconOptions(page);
  await chooseIconMeasure(page, "format", "PNG");
  if (releaseBaseline) await page.waitForFunction(selector => {
    const image = document.querySelector<HTMLImageElement>(selector);
    return image?.src.startsWith("data:image/png") && image.complete && image.naturalWidth > 0;
  }, previewSelector, { timeout: 30000 });
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pngDownload = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const pngPath = join(out, "shot.png"); await (await pngDownload).saveAs(pngPath);
  const png = await readFile(pngPath);
  const raster = await page.evaluate(async data => { const image = new Image(); image.src = `data:image/png;base64,${data}`; await image.decode(); const canvas = document.createElement("canvas"); canvas.width = image.width; canvas.height = image.height; const ctx = canvas.getContext("2d")!; ctx.drawImage(image, 0, 0); const pixels = ctx.getImageData(0, 0, image.width, image.height).data; let opaque = 0; const colors = new Set<string>(); for (let i=0;i<pixels.length;i+=4) if (pixels[i+3]) { opaque++; colors.add(`${pixels[i]},${pixels[i+1]},${pixels[i+2]},${pixels[i+3]}`); } return { width: image.width, height: image.height, opaque, colors: colors.size }; }, png.toString("base64"));
  assert(raster.width > 0 && raster.height > 0 && raster.opaque > 0 && raster.colors > 1);
  console.log(JSON.stringify({ exports: "pass", svg: parsed, pdfBytes: pdf.length, raster }));
  {
    let documentPath: string | null = null;
    if (baseline) {
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      const snapshotAction = snapshotJsonAction(page);
      const snapshotOffered = await snapshotAction.count();
      if (releaseBaseline) assert.equal(snapshotOffered, 1, "Fresh Shooting release must expose Export Document as JSON");
      if (snapshotOffered) {
        const snapshotDownload = page.waitForEvent("download", { timeout: 30000 });
        await snapshotAction.click();
        const snapshot = await snapshotDownload;
        assert.equal(snapshot.suggestedFilename(), "shooting.snapshot.json");
        documentPath = join(out, snapshot.suggestedFilename());
        await snapshot.saveAs(documentPath);
        assert(JSON.stringify(JSON.parse(await readFile(documentPath, "utf8"))).includes("ellipse"), "Snapshot does not include ellipse");
      } else {
        await page.keyboard.press("Escape");
        console.log(JSON.stringify({ snapshotExport: "not offered" }));
      }
    }
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const archiveDownload = page.waitForEvent("download", { timeout: 30000 });
    await page.getByText("Export Document", { exact: true }).click();
    const archive = await archiveDownload;
    const archivePath = join(out, archive.suggestedFilename());
    await archive.saveAs(archivePath);
    if (byteFile) {
      const expectedReference = verifyArchivedBridge(await readFile(archivePath), await readFile(model));
      const sceneUsesArchivedTree = await page.locator(worldSelector).evaluateAll(
        (surfaces, reference) => surfaces.some(surface => surface.getAttribute("data-meshes-json")?.includes(reference)),
        expectedReference,
      );
      assert(sceneUsesArchivedTree, "The archived Bridge tree is not the tree published by the scene");
    }
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
    observeLocalRequests(context);
    try {
      const reopened = await context.newPage();
      await reopened.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
      await waitForShotPreview(reopened);
      await reopened.getByRole("menuitem", { name: "File", exact: true }).click();
      const picker = reopened.waitForEvent("filechooser", { timeout: 30000 });
      await reopened.getByText("Import Document…", { exact: true }).click();
      await (await picker).setFiles(archivePath);
      await reopened.getByRole("button", { name: "Artifact", exact: true }).click();
      if (baseline) {
        await openIconOptions(reopened);
        await iconMeasure(reopened, "shape").filter({ hasText: "Ellipse" }).waitFor({ timeout: 30000 });
      } else {
        const stem = basename(model).replace(/\.glb$/i, "");
        await reopened.getByText(stem, { exact: true }).waitFor({ timeout: 30000 });
        await reopened.locator("canvas").first().waitFor({ state: "visible", timeout: 30000 });
        if (byteFile) {
          await openIconOptions(reopened);
          await chooseIconMeasure(reopened, "format", "SVG");
          const restored = await exportSvg(reopened, "reopened.svg");
          assert.deepEqual(restored.coordinates, coordinates, "Archived byte-file geometry differs in a fresh browser context");
        }
        await reopened.screenshot({ path: join(out, "reopened.png") });
      }
      console.log(JSON.stringify({ archiveReopen: "pass", document: documentPath, archive: archivePath, asset: baseline ? null : basename(model), shape: baseline ? "Ellipse" : null }));
    } finally { await context.close(); }
  }
  if (releaseBaseline) {
    const world = page.locator(worldSelector).first();
    const previous = await world.getAttribute("data-viewport-camera-json");
    assert(previous, "Expected the 3D viewport camera pose");
    await world.hover();
    await page.mouse.wheel(0, -420);
    await page.waitForFunction(({ selector, previous }) => {
      const current = document.querySelector(selector)?.getAttribute("data-viewport-camera-json");
      if (!current) return false;
      const before = JSON.parse(previous), after = JSON.parse(current);
      return before.zoom !== after.zoom || before.position.some((value: number, index: number) => value !== after.position[index]);
    }, { selector: worldSelector, previous }, { timeout: 30000 });
    console.log(JSON.stringify({ previewRefresh: "pass", viewportZoom: "pass" }));
  }
  assert.deepEqual(errors, []);
  if (releaseBaseline || !baseline) assert.deepEqual([...outsideOrigins].sort(), [], "Standalone Shooting requested an external origin");
  console.log(JSON.stringify({ result: "pass", fixture: baseline ? "default" : basename(model), svg: parsed, pdfBytes: pdf.length, raster, screenshot: baseline ? null : join(out, "import.png"), note: "Canvas change and asset label are smoke checks; inspect the screenshot for recognizability and fidelity." }));
} finally { await browser.close(); }
