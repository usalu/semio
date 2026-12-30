/** 🕰️ Checks the visible import phases while native geometry is prepared. */
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcLargePreviewFixture } from "./ifc-large-preview-fixture.ts";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated", "poc-import-progress"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("native geometry progress appears between localized reading and the ready view", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");
    await page.evaluate(() => {
      const status = document.querySelector("#status")!;
      const labels: string[] = [];
      const observer = new MutationObserver(() => {
        const label = status.textContent!.split(" · ", 1)[0]!;
        if (label && label !== labels.at(-1)) labels.push(label);
      });
      observer.observe(status, { subtree: true, childList: true, characterData: true });
      Object.assign(window, { ifcImportLabels: labels });
    });
    await page.locator("#file").setInputFiles({ name: "many-beams.ifc", mimeType: "application/x-ifc", buffer: await makeIfcLargePreviewFixture() });
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Bereit") && !document.querySelector<HTMLButtonElement>("#export")?.disabled, undefined, { timeout: 90000 });
    const labels = await page.evaluate(() => (window as unknown as { ifcImportLabels: string[] }).ifcImportLabels);
    const geometry = labels.indexOf("IFC-Geometrie wird erstellt");
    const preview = labels.lastIndexOf("Vorschau wird vorbereitet");
    expect(labels[0]).toBe("IFC wird gelesen");
    expect(geometry).toBeGreaterThan(labels.lastIndexOf("IFC wird gelesen"));
    expect(preview).toBeGreaterThan(geometry);
    expect(labels.at(-1)).toBe("Bereit");
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);
