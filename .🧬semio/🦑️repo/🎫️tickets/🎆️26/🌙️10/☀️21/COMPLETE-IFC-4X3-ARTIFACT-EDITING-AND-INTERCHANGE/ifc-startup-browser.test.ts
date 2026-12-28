import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-startup.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("only the small chooser loads initially and a failed editor request can retry", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ locale: "de-CH" });
    const requested: URL[] = [];
    page.on("request", request => requested.push(new URL(request.url())));
    let failed = false;
    await page.route(url => url.pathname === vector.application, async route => {
      if (failed) await route.continue();
      else {
        failed = true;
        await route.abort("connectionreset");
      }
    });
    await page.goto(origin);
    const language = page.locator("#language");
    expect(await language.inputValue()).toBe(vector.initialLocale);
    expect(requested.some(url => url.pathname === vector.loader)).toBe(true);
    expect(requested.some(url => url.pathname === vector.application || url.pathname === vector.worker)).toBe(false);
    expect((await stat(join(directory, vector.loader))).size).toBeLessThan(vector.loaderByteLimit);
    await language.selectOption(vector.selectedLocale);
    const retry = page.getByRole("button", { name: "Erneut versuchen" });
    await retry.waitFor({ timeout: 5000 });
    expect(await page.locator("#editor").isVisible()).toBe(false);
    await retry.click();
    await page.getByRole("button", { name: "Beispielwand öffnen" }).waitFor({ timeout: 5000 });
    expect(await page.locator("html").getAttribute("lang")).toBe(vector.selectedLocale);
    expect(await page.locator("#loader-status").textContent()).toBe("");
    const loads = requested.filter(url => url.pathname === vector.application);
    expect(loads.length).toBe(2);
    expect(loads[0]!.searchParams.get("v")).toMatch(/^[a-f0-9]{16}$/);
    expect(loads[1]!.searchParams.get("v")).toBe(loads[0]!.searchParams.get("v"));
    expect(loads[1]!.searchParams.get("retry")).toBe("1");
    await page.locator("#new-edition").selectOption("IFC4");
    const worker = page.waitForRequest(request => new URL(request.url()).pathname === vector.worker);
    await page.locator("#new-document").click();
    expect(new URL((await worker).url()).searchParams.get("v")).toMatch(/^[a-f0-9]{16}$/);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
