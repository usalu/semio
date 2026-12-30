import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { globalIdFixture } from "./ifc-global-id-search-fixture.ts";
const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("GlobalId duplicates page deterministically through a large population", async () => {
  const { server, origin } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const extra = Array.from({length: 10000}, (_, i) => "#" + (3000+i) + "=IFCGROUP('" + (i < 320 ? "0AAAAAAAAAAAAAAAAAAAAA" : "0CCCCCCCCCCCCCCCCCCCCC") + "',$,'Group " + i + "',$,$);").join("\n");
    const source = globalIdFixture("IFC4X3_ADD2").toString().replace("ENDSEC;\nEND-ISO-10303-21;", extra + "\nENDSEC;\nEND-ISO-10303-21;");
    await page.locator("#file").setInputFiles({name:"large.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.waitForFunction(() => document.querySelector("#document-filename")?.textContent === "large.ifc");
    const query = page.locator("#entity-search"), entity = page.locator("#entity"), started = performance.now();
    await query.fill("0AAAAAAAAAAAAAAAAAAAAA");
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.endsWith(" / 322"));
    const elapsed = performance.now() - started;
    await entity.selectOption("1001");
    await page.locator("#search-next").click();
    expect(await entity.inputValue()).toBe("1001");
    expect(await entity.locator('option[value="3319"]').count()).toBe(1);
    await entity.selectOption("3319");
    expect(await page.locator("#name").inputValue()).toBe("Group 319");
    await page.locator("#search-previous").click();
    expect(await entity.inputValue()).toBe("3319");
    const evidence = await page.evaluate(async () => {
      const input = document.querySelector<HTMLInputElement>("#entity-search")!;
      const result = document.querySelector("#search-result")!;
      const query = (value: string) => {
        input.value = value;
        input.dispatchEvent(new Event("input", {bubbles:true}));
        return result.textContent;
      };
      const indexed = query("0CCCCCCCCCCCCCCCCCCCCC");
      const progress = query("Group");
      const replaced = query("0BBBBBBBBBBBBBBBBBBBBB");
      await new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      return { indexed, progress, replaced, settled: result.textContent };
    });
    expect(evidence.indexed).toBe("1–256 / 9680");
    expect(evidence.progress).toContain("Searching entities");
    expect(evidence.replaced).toBe("No matching entities");
    expect(evidence.settled).toBe("No matching entities");
    console.log(JSON.stringify({entities:10004,duplicates:322,searchMs:elapsed}));
  } finally { await browser.close(); await closeStaticSite(server); }
}, 120000);
