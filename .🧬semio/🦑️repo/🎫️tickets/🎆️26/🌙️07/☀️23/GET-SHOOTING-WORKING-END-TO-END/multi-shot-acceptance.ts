import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Page } from "playwright";
import { unzipSync, strFromU8 } from "fflate";
import { strict as assert } from "node:assert";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: multi-shot-acceptance.ts <fresh-release-url>");
const fixture = JSON.parse(await readFile(join(import.meta.dir, "multi-shot-fixture.json"), "utf8")) as {
  version: number; archive: string; presets: { label: string; format: string; shape: string }[];
};
assert.equal(fixture.version, 1);
const out = join(import.meta.dir, "🗑️generated", "multi-shot-acceptance");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
type Shot = { id: string; label: string; format: string; shape: string; cameraId: string | null };
async function snapshot(page: Page, name: string): Promise<{ shots: Shot[]; activeShotId: string }> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Snapshot JSON", { exact: true }).click();
  const download = await pending;
  assert.equal(download.suggestedFilename(), "shooting.snapshot.json");
  const path = join(out, name);
  await download.saveAs(path);
  const value = JSON.parse(await readFile(path, "utf8"));
  assert(Array.isArray(value.shots));
  return value;
}
try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(response?.ok());
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.getByText("Default Base Icon", { exact: true }).waitFor({ timeout: 120000 });
  await page.locator(".semio-icon-render-host img").first().waitFor({ state: "visible", timeout: 120000 });
  const before = await snapshot(page, "before.json");
  assert(before.shots.length > 0);
  await page.getByRole("button", { name: "Catalogue", exact: true }).click();
  for (const preset of fixture.presets) await page.getByText(preset.label, { exact: true }).click();
  const after = await snapshot(page, "after.json");
  assert.equal(after.shots.length, before.shots.length + fixture.presets.length);
  assert.deepEqual(after.shots.slice(0, before.shots.length), before.shots);
  fixture.presets.forEach((preset, index) => {
    const shot = after.shots[before.shots.length + index];
    assert.deepEqual([shot.label, shot.format, shot.shape], [`Shot ${before.shots.length + index + 1}`, preset.format, preset.shape]);
    assert(shot.id && shot.cameraId);
  });
  assert.equal(after.activeShotId, after.shots.at(-1)?.id);
  assert.equal(new Set(after.shots.map(shot => shot.id)).size, after.shots.length);
  const names = after.shots.map(shot => {
    assert.match(shot.label, /^[A-Za-z0-9 _()-]+$/);
    assert(["svg", "png"].includes(shot.format));
    return `${shot.label}.${shot.format}`;
  });
  assert.equal(new Set(names.map(name => name.toLowerCase())).size, names.length);
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 120000 });
  await page.getByText("Export All Shots", { exact: true }).click();
  const archive = await pending;
  assert.equal(archive.suggestedFilename(), fixture.archive);
  const archivePath = join(out, fixture.archive);
  await archive.saveAs(archivePath);
  const bytes = await readFile(archivePath);
  assert(bytes.length > 0);
  const entries = unzipSync(bytes);
  assert.deepEqual(Object.keys(entries).sort(), names.toSorted());
  for (const name of names) {
    const content = entries[name];
    assert(content.length > 0, name);
    if (name.endsWith(".png")) assert.deepEqual([...content.slice(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10]);
    else {
      const svg = strFromU8(content);
      const parsed = await page.evaluate(text => {
        const doc = new DOMParser().parseFromString(text, "image/svg+xml");
        return { root: doc.documentElement.localName, error: !!doc.querySelector("parsererror"), geometry: doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect").length };
      }, svg);
      assert.equal(parsed.root, "svg");
      assert(!parsed.error && parsed.geometry > 0, name);
    }
  }
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ multiShot: "pass", names, bytes: bytes.length }));
} finally {
  await browser.close();
}
