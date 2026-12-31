import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Page } from "playwright";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdir, readFile } from "node:fs/promises";
import { basename, join } from "node:path";

const [url, forestPath] = process.argv.slice(2);
if (!url || !forestPath) throw new Error("Usage: import-retry-acceptance.ts <fresh-release-url> <forest.glb>");
const fixture = JSON.parse(await readFile(join(import.meta.dir, "import-retry-fixture.json"), "utf8"));
assert.equal(fixture.version, 1);
const invalid = Buffer.from(fixture.invalidHex, "hex");
const validator = createRequire(import.meta.url)("gltf-validator");
const invalidReport = await validator.validateBytes(new Uint8Array(invalid), { uri: fixture.invalidName });
assert(invalidReport.issues.numErrors > 0);
assert(invalidReport.issues.messages.some((item: { code: string }) => item.code === fixture.invalidValidatorCode));
const forest = await readFile(forestPath);
assert.equal(forest.length, fixture.forestBytes);
assert.equal(createHash("sha256").update(forest).digest("hex"), fixture.forestSha256);
const out = join(import.meta.dir, "🗑️generated", "import-retry-acceptance");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
const preview = ".semio-icon-render-host img";

async function snapshot(name: string): Promise<{ assets: { id: string; name: string }[]; activeAssetId: string }> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Snapshot JSON", { exact: true }).click();
  const download = await pending;
  assert.equal(download.suggestedFilename(), "shooting.snapshot.json");
  const path = join(out, name);
  await download.saveAs(path);
  const value = JSON.parse(await readFile(path, "utf8"));
  assert(Array.isArray(value.assets));
  return value;
}

async function geometry(page: Page, name: string) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const path = join(out, name);
  await (await pending).saveAs(path);
  return page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    const elements = [...doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect")];
    const fields = ["d", "points", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "width", "height", "transform"];
    if (doc.documentElement.localName !== "svg" || doc.querySelector("parsererror") || elements.length === 0) throw new Error("Expected SVG geometry");
    return elements.map(element => [element.localName, ...fields.map(field => element.getAttribute(field))]);
  }, await readFile(path, "utf8"));
}

async function openPicker() {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.getByText("Import 3D model…", { exact: true }).click();
  return pending;
}

try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(response?.ok());
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.getByText("Default Base Icon", { exact: true }).waitFor({ timeout: 120000 });
  const image = page.locator(preview).first();
  await image.waitFor({ state: "visible", timeout: 120000 });
  const originalPreview = await image.evaluate(async element => { const img = element as HTMLImageElement; await img.decode(); return img.src; });
  const before = await snapshot("before.json");
  const baseline = await geometry(page, "before.svg");
  const notice = page.getByText(fixture.invalidNotice, { exact: true });
  await (await openPicker()).setFiles({ name: fixture.invalidName, mimeType: "model/gltf-binary", buffer: invalid });
  await notice.waitFor({ state: "visible", timeout: 30000 });
  const rejected = await snapshot("rejected.json");
  assert.deepEqual(rejected.assets, before.assets, "Rejected import changed the asset roster");
  assert.equal(rejected.activeAssetId, before.activeAssetId);
  await (await openPicker()).setFiles(forestPath);
  const stem = basename(forestPath).replace(/\.glb$/i, "");
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await page.getByText(stem, { exact: true }).waitFor({ timeout: 30000 });
  await page.waitForFunction(({ selector, original }) => {
    const img = document.querySelector<HTMLImageElement>(selector);
    return !!img && img.src !== original && img.complete && img.naturalWidth > 0;
  }, { selector: preview, original: originalPreview }, { timeout: 30000 });
  const recovered = await snapshot("recovered.json");
  assert.equal(recovered.assets.length, before.assets.length + 1);
  assert.deepEqual(recovered.assets.slice(0, before.assets.length), before.assets);
  assert.equal(recovered.assets.at(-1)?.name, stem);
  assert.equal(recovered.activeAssetId, recovered.assets.at(-1)?.id);
  const after = await geometry(page, "recovered.svg");
  assert.notDeepEqual(after, baseline, "Forest model did not change SVG geometry");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ importRetry: "pass", invalidCode: fixture.invalidValidatorCode, forest: stem, svgElements: after.length }));
} finally {
  await browser.close();
}
