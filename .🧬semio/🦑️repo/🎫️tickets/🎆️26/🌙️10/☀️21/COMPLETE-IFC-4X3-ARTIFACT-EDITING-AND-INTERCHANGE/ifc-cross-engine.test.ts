import { expect, test } from "bun:test";
import { chromium, firefox, webkit, type Browser } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { unzipSync, zipSync } from "fflate";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const engines = { chromium, firefox, webkit };
const engine = process.env.IFC_TEST_BROWSER as keyof typeof engines;
if (!(engine in engines)) throw Error("Set IFC_TEST_BROWSER to chromium, firefox or webkit.");
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test(engine + " renders, edits, saves a draft and round-trips an IFCZIP", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const options = { acceptDownloads: true, viewport: { width: 390, height: 844 } };
  let browser: Browser | undefined;
  try {
    browser = await engines[engine].launch();
    const page = await browser.newPage(options);
    page.setDefaultTimeout(10000);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const startEditor = async () => {
      await page.locator("#language").selectOption("en");
      try { await page.locator("#editor").waitFor(); }
      catch (failure) {
        const status = await page.locator("#loader-status").textContent();
        const detail = await page.evaluate(async () => {
          try { await import(new URL("./app.js", location.href).href); return ""; }
          catch (error) { return String(error); }
        });
        throw new Error("IFC editor startup: " + status + " · " + [detail, ...errors].filter(Boolean).join(" · "), { cause: failure });
      }
    };
    const source = await readFile(join(directory, "wall.ifc"));
    await page.goto(origin);
    const locale = page.locator("#language");
    expect(await locale.inputValue()).toBe("");
    await startEditor();
    const archive = Buffer.from(zipSync({ "cross-engine.ifc": source }, { level: 6 }));
    await page.locator("#file").setInputFiles({ name: "cross-engine.ifczip", mimeType: "application/zip", buffer: archive });
    await page.locator("#entity").selectOption("16");
    await page.locator("#view-direction").selectOption("front");
    const view = page.locator("#view");
    expect(await view.evaluate((canvas: HTMLCanvasElement) => {
      const pixels = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
      return pixels?.some((value, index) => index % 4 === 3 && value > 0);
    })).toBe(true);
    const name = page.locator("#name");
    await name.fill("Cross-engine IFC wall");
    await page.locator("#apply").click();
    await page.locator("#draft-save").click();
    try {
      await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
    } catch (failure) {
      throw new Error("IFC draft status: " + await page.locator("#status").textContent(), { cause: failure });
    }
    await page.reload();
    expect(await locale.inputValue()).toBe("");
    await startEditor();
    await page.locator("#draft-resume").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft restored");
    await page.locator("#entity").selectOption("16");
    expect(await name.inputValue()).toBe("Cross-engine IFC wall");
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export-zip").click()]);
    expect(download.suggestedFilename()).toBe("cross-engine.ifczip");
    const output = unzipSync(await readFile((await download.path())!));
    expect(Object.keys(output)).toEqual(["cross-engine.ifc"]);
    expect(Buffer.from(output["cross-engine.ifc"]!).toString()).toBe(source.toString().replace("Demo Wall", "Cross-engine IFC wall"));
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);
