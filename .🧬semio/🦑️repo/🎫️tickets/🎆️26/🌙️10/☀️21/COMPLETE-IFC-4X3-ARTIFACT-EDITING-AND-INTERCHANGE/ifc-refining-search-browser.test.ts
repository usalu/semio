import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("refining a large entity search examines only prior matches until an edit changes the model", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.addInitScript(() => {
      const state = { checks: 0 };
      Object.assign(window, { ifcSearchEvidence: state });
      const normalize = String.prototype.normalize;
      String.prototype.normalize = function (form) {
        if (String(this).startsWith("Needle ")) state.checks++;
        return normalize.call(this, form);
      };
    });
    const checks = (reset = false) => page.evaluate(clear => {
      const state = (window as unknown as { ifcSearchEvidence: { checks: number } }).ifcSearchEvidence;
      const count = state.checks;
      if (clear) state.checks = 0;
      return count;
    }, reset);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    const base = await readFile(join(directory, "wall.ifc"), "utf8");
    const names = Array.from({ length: 3072 }, (_, index) => "Needle " + (index < 64 ? "special " : "regular ") + index);
    const records = names.map((value, index) =>
      `#${1000 + index}=IFCWALL('0${String(index).padStart(21, "0")}',$,'${value}',$,$,$,$,$,.NOTDEFINED.);`);
    const source = base.replace(/ENDSEC;\nEND-ISO/u, records.join("\n") + "\nENDSEC;\nEND-ISO");
    await page.locator("#file").setInputFiles({ name: "many.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    const search = page.locator("#entity-search"), entity = page.locator("#entity");
    await entity.selectOption("16");
    await checks(true);
    const result = (count: number) => page.waitForFunction(value =>
      document.querySelector("#search-result")?.textContent?.endsWith(" / " + value), count);
    const broad = "needle special", narrow = "needle special 2";
    const count = (query: string) => names.filter(value => value.toLowerCase().includes(query)).length;
    await search.fill(broad);
    await result(count(broad));
    expect(await checks(true)).toBe(names.length);
    await search.fill(narrow);
    await result(count(narrow));
    expect(await checks()).toBeLessThanOrEqual(count(broad));
    expect(await entity.inputValue()).toBe("16");
    await page.locator("#name").fill("Needle special 2 renamed");
    await page.locator("#apply").click();
    await result(count(narrow) + 1);
    expect(await entity.inputValue()).toBe("16");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
