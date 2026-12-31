import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { cases, verifyConvertedGlb, verifyInputs } from "./model-formats-input.ts";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: model-formats-acceptance.ts <fresh-release-url>");
await verifyInputs();
const out = join(import.meta.dir, "🗑️generated", "model-formats-acceptance");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
type Asset = { id: string; name: string; url: string; format: string };
async function snapshot(name: string): Promise<{ assets: Asset[]; activeAssetId: string }> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Snapshot JSON", { exact: true }).click();
  const download = await pending;
  assert.equal(download.suggestedFilename(), "shooting.snapshot.json");
  const path = join(out, name); await download.saveAs(path);
  const result = JSON.parse(await readFile(path, "utf8"));
  assert(Array.isArray(result.assets));
  return result;
}
try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(response?.ok());
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.getByText("Default Base Icon", { exact: true }).waitFor({ timeout: 120000 });
  const selector = ".semio-icon-render-host img";
  const image = page.locator(selector).first();
  await image.waitFor({ state: "visible", timeout: 120000 });
  const original = await image.evaluate(async element => { const img = element as HTMLImageElement; await img.decode(); return img.src; });
  let state = await snapshot("before.json");
  for (const row of cases) {
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
    await page.getByText("Import 3D model…", { exact: true }).click();
    await (await chooser).setFiles({ name: row.name, mimeType: "application/octet-stream", buffer: row.bytes });
    const artifact = page.getByRole("button", { name: "Artifact", exact: true });
    const pressed = await artifact.getAttribute("aria-pressed");
    assert(pressed === "true" || pressed === "false", "Artifact must expose its open state");
    if (pressed === "false") await artifact.click();
    await page.getByRole("button", { name: "Artifact", exact: true, pressed: true }).waitFor({ timeout: 30000 });
    const name = row.name.slice(0, -row.extension.length - 1);
    await page.getByText(name, { exact: true }).waitFor({ timeout: 30000 });
    const next = await snapshot(`${row.extension}.json`);
    assert.equal(next.assets.length, state.assets.length + 1, row.name);
    assert.deepEqual(next.assets.slice(0, state.assets.length), state.assets);
    const asset = next.assets.at(-1)!;
    assert.equal(asset.name, name);
    assert.equal(asset.format, "glb");
    assert.equal(next.activeAssetId, asset.id);
    await verifyConvertedGlb(asset.url, row);
    state = next;
  }
  await page.waitForFunction(({ selector, original }) => {
    const img = document.querySelector<HTMLImageElement>(selector);
    return !!img && img.src !== original && img.complete && img.naturalWidth > 0;
  }, { selector, original }, { timeout: 30000 });
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const path = join(out, "converted.svg"); await (await pending).saveAs(path);
  const svg = await readFile(path, "utf8");
  const geometry = await page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    return { root: doc.documentElement.localName, error: !!doc.querySelector("parsererror"), elements: doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect").length };
  }, svg);
  assert.equal(geometry.root, "svg");
  assert(!geometry.error && geometry.elements > 0);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ formats: cases.map(row => row.extension), geometry: geometry.elements }));
} finally {
  await browser.close();
}
