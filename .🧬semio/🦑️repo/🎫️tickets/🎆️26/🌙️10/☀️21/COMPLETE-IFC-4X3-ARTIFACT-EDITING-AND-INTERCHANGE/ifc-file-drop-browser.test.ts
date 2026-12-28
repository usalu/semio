import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("dropping a file uses the native IFC reader and requires one source", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const drop = (count: number) => page.evaluate(async count => {
      const source = await (await fetch("./wall.ifc")).blob();
      const data = new DataTransfer();
      for (let index = 0; index < count; index++) data.items.add(new File([source], "native-" + index + ".upload", { type: "application/x-ifc" }));
      const view = document.querySelector("#view")!;
      const over = !view.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer: data }));
      const hint = !document.querySelector<HTMLElement>("#drop-overlay")?.hidden;
      const accepted = !view.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: data }));
      return { over, hint, accepted };
    }, count);
    expect(await drop(1)).toEqual({ over: true, hint: true, accepted: true });
    await page.locator("#entity").selectOption("16");
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
    expect(await page.locator("#drop-overlay").isVisible()).toBe(false);
    expect(await drop(2)).toEqual({ over: true, hint: true, accepted: true });
    expect(await page.locator("#status").textContent()).toBe("Drop one IFC file");
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
