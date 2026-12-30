import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Browser } from "playwright";
import scalar from "./ifc-scalar-property-edit.json";
import scenario from "./ifc-property-set-rename.json";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { propertySetRenameFixture } from "./ifc-property-set-rename-fixture.mjs";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const expected = process.env.IFC_EXPECTED_MANIFEST_SHA256;
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function verifyAssets() {
  const pin = process.env.IFC_POC_TEST_MANIFEST;
  if (pin) {
    expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
    if (expected) expect(expected).toBe(pin);
    return;
  }
  expect(expected).toMatch(/^[a-f0-9]{64}$/);
  const manifest = await readFile(join(directory, ".ifc-poc.json"));
  expect(sha(manifest)).toBe(expected);
  const files = JSON.parse(manifest.toString()).files as { path: string; bytes: number; sha256: string }[];
  expect(files).toHaveLength(8);
  const names = new Set<string>();
  for (const row of files) {
    expect(row.path).toMatch(/^[A-Za-z0-9_.-]+$/);
    expect(names.has(row.path)).toBe(false);
    names.add(row.path);
    const bytes = await readFile(join(directory, row.path));
    expect(bytes.length).toBe(row.bytes);
    expect(sha(bytes)).toBe(row.sha256);
  }
}

test("property set Name and inspector labels stay synchronized through history", async () => {
  await verifyAssets();
  expect([scalar.product, scalar.set, scalar.relation]).toEqual([scenario.product, scenario.set, scenario.relation]);
  const text = await readFile(join(directory, "wall.ifc"), "utf8");
  const { tail, original, before, edited } = propertySetRenameFixture(text, scalar, scenario);
  expect(tail).toBeGreaterThan(0);
  expect(original.toString().split(before.toString())).toHaveLength(2);
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "property-set-rename.ifc", mimeType: "application/x-ifc", buffer: original });
    const entity = page.locator("#entity"), selector = page.locator("#property-selector");
    await entity.selectOption(String(scenario.product));
    await page.locator("#inspect-properties").click();
    const labels = async (setName: string) => {
      await page.waitForFunction(count => document.querySelectorAll("#property-selector option").length === count, scenario.properties.length);
      expect(await selector.locator("option").count()).toBe(scenario.properties.length);
      for (const property of scalar.properties) {
        expect(await selector.locator('option[value="' + property.id + '"]').textContent()).toBe(setName + " · " + property.name);
      }
    };
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await labels(scenario.before);
    expect(await download()).toEqual(original);
    await entity.selectOption(String(scenario.set));
    await page.locator("#field").selectOption("name");
    expect(await page.locator("#name").inputValue()).toBe(scenario.before);
    await page.locator("#name").fill(scenario.after);
    await page.locator("#apply").click();
    expect(await download()).toEqual(edited);
    await entity.selectOption(String(scenario.product));
    await labels(scenario.after);
    await page.locator("#undo").click();
    expect(await entity.inputValue()).toBe(String(scenario.product));
    expect(await download()).toEqual(original);
    await labels(scenario.before);
    await page.locator("#redo").click();
    expect(await entity.inputValue()).toBe(String(scenario.product));
    expect(await download()).toEqual(edited);
    await labels(scenario.after);
    await verifyAssets();
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);
