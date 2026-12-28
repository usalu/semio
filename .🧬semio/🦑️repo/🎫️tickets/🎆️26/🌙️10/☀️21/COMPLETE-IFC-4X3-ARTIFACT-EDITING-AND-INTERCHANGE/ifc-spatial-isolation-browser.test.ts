import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const records = [
  "#24=IFCBUILDINGSTOREY('0CCCCCCCCCCCCCCCCCCCCC',$,'Level A',$,$,$,$,$,.ELEMENT.,$);",
  "#25=IFCRELAGGREGATES('0DDDDDDDDDDDDDDDDDDDDD',$,$,$,#8,(#24));",
  "#26=IFCRELCONTAINEDINSPATIALSTRUCTURE('0EEEEEEEEEEEEEEEEEEEEE',$,$,$,(#16),#24);",
  "#27=IFCWALL('0FFFFFFFFFFFFFFFFFFFFF',$,'Outside wall',$,$,#9,#15,$,.NOTDEFINED.);",
];

test("isolating the selected storey renders its visible descendants and preserves the native file", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.addInitScript(() => {
      const state = { fills: 0 };
      Object.assign(window, { spatialIsolationEvidence: state });
      const canvas = CanvasRenderingContext2D.prototype;
      const clearRect = canvas.clearRect, fill = canvas.fill;
      canvas.clearRect = function (...args) {
        if (this.canvas.id === "view") state.fills = 0;
        return clearRect.apply(this, args);
      };
      canvas.fill = function (...args: Parameters<typeof fill>) {
        if (this.canvas.id === "view") state.fills++;
        return fill.apply(this, args);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    const sample = await readFile(join(directory, "wall.ifc"), "utf8");
    const source = Buffer.from(sample.replace(/ENDSEC;\nEND-ISO/u, records.join("\n") + "\nENDSEC;\nEND-ISO"));
    await page.locator("#file").setInputFiles({ name: "spatial-isolation.ifc", mimeType: "application/x-ifc", buffer: source });
    const paints = (fills: number) => page.waitForFunction(count =>
      (window as unknown as { spatialIsolationEvidence: { fills: number } }).spatialIsolationEvidence.fills === count, fills);
    await paints(24);
    await page.locator("#spatial-open").click();
    await page.locator("[data-spatial-open='8']").click();
    await page.locator("[data-spatial-select='24']").click();
    const isolate = page.locator("#isolate");
    await isolate.click({ timeout: 5000 });
    await paints(12);
    expect(await isolate.getAttribute("aria-pressed")).toBe("true");
    expect(await page.locator("#entity").inputValue()).toBe("24");
    await isolate.click();
    await paints(24);
    await page.locator("#entity").selectOption("16");
    await page.locator("#hide-selection").click();
    await paints(12);
    await page.locator("[data-spatial-select='24']").click();
    await isolate.click();
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("This selection has no visible geometry"));
    expect(await isolate.getAttribute("aria-pressed")).toBe("false");
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
