/** 🔄 Cancels a progressing slab inspection and retries the same selection in the browser. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Browser } from "playwright";
import plan from "./ifc-slab-cut-browser.json";
import retry from "./ifc-slab-cut-retry-cases.json";

test("a cancelled slab inspection closes and retries without changing the IFC", async () => {
  const candidate = process.env.IFC_POC_TEST_DIR;
  if (!candidate) throw new Error("Provide the isolated IFC build");
  const staticHost = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
  const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(staticHost).href);
  const { origin, server } = await serveStaticSite(resolve(candidate));
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(7500);
    const save = async () => {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await download.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(plan.edition);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    await page.locator("#prism-kind").selectOption("slab");
    for (const [field, value] of Object.entries(plan.slab)) await page.locator("#wall-" + field).fill(String(value));
    await page.locator("#wall-create").click();
    const original = (await save()).toString("utf8");
    const rows = Array.from({ length: retry.unreferencedRows }, (_, n) =>
      "#" + (retry.firstId + n) + "=IFCCARTESIANPOINT((0.,0.,0.));").join("\n");
    const fixture = Buffer.from(original
      .replace(/(FILE_NAME\()'[^']*'/u, "$1'" + retry.draftName + "'")
      .replace(/ENDSEC;(?=\s+END-ISO-10303-21;)/u, rows + "\nENDSEC;"));
    expect(fixture.length).toBeGreaterThan(original.length);
    await page.locator("#file").setInputFiles({ name: retry.sourceFile, mimeType: "application/x-ifc", buffer: fixture });
    await page.waitForFunction(name => (document.querySelector("#document-name") as HTMLInputElement)?.value === name, retry.draftName);
    await page.locator("#entity").selectOption(plan.host);
    await page.locator("#export:enabled").waitFor();
    await page.evaluate(running => {
      const status = document.querySelector("#status")!;
      const cancel = document.querySelector<HTMLButtonElement>("#cancel")!;
      const observer = new MutationObserver(() => {
        if (!status.textContent?.startsWith(running) || cancel.disabled) return;
        observer.disconnect();
        cancel.click();
      });
      observer.observe(status, { subtree: true, childList: true, characterData: true });
    }, retry.running);
    const details = page.locator("#slab-cut-authoring");
    const title = details.locator(":scope > summary");
    await title.click();
    await page.getByText(retry.cancelled, { exact: true }).waitFor();
    expect(await details.getAttribute("open")).toBeNull();
    expect(await title.evaluate(element => element === document.activeElement)).toBe(true);
    await page.locator("#export:enabled").waitFor();
    await title.press("Enter");
    await details.getByRole("button", { name: "Create slab opening", exact: true }).waitFor();
    expect(await save()).toEqual(fixture);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 25_000);
