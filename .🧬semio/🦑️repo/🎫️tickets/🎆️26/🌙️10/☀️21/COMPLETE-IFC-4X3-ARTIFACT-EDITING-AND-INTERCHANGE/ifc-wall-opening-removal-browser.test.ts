/** 🧱 Verifies that removing a cut preserves the IFC wall and reverses the preview. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("removes a hosted opening and its void relation while retaining the selected wall", async () => {
  const original = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url));
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const centre = (opaque: boolean) => page.waitForFunction(value => {
      const canvas = document.querySelector<HTMLCanvasElement>("#view");
      const alpha = canvas?.getContext("2d")?.getImageData(Math.floor(canvas.width / 2), Math.floor(canvas.height / 2), 1, 1).data[3];
      return alpha !== undefined && (alpha > 127) === value;
    }, opaque);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({ name: "hosted-opening.ifc", mimeType: "application/x-ifc", buffer: original });
    const selection = page.locator("#entity");
    await selection.selectOption("33");
    await page.locator("#view-direction").selectOption("front");
    await page.locator("#frame-controls").waitFor({ state: "hidden" });
    await centre(false);
    await page.locator("#delete-occurrence summary").click();
    await page.locator("#delete-occurrence-apply").click();
    await centre(true).catch(async cause => {
      throw new Error("The host cut remained visible: " + await page.locator("#status").textContent(), { cause });
    });
    expect(await selection.inputValue()).toBe("21");
    const expected = original.toString().replace(/#33=IFCOPENINGELEMENT[^;]+;/u, "").replace(/#34=IFCRELVOIDSELEMENT[^;]+;/u, "");
    expect(await save()).toEqual(Buffer.from(expected));
    await page.locator("#undo").click();
    await centre(false);
    expect(await save()).toEqual(original);
    await page.locator("#redo").click();
    await centre(true);
    const removed = await save();
    expect(removed).toEqual(Buffer.from(expected));
    if (process.env.IFC_CAPTURE_OPENING_REMOVAL === "1") await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-opening-browser-removed.ifc"), removed);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
