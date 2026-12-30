/** 📇 Verifies forward and reverse draft navigation with same-named native files. */
import { test, expect } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Browser, type Locator } from "playwright";
import plan from "./ifc-draft-history-pagination-cases.json";

test("draft document and revision pages return to exactly the previous identities", async () => {
  const directory = process.env.IFC_POC_TEST_DIR;
  if (!directory) throw new Error("Provide an isolated IFC build");
  const hostPath = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
  const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(hostPath).href);
  const { origin, server } = await serveStaticSite(resolve(directory));
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage();
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const save = async () => {
      await page.locator("#draft-save").click();
      await page.locator("#draft-status").getByText("Local draft saved", { exact: true }).waitFor();
    };
    for (let count = 0; count < plan.documents; count++) {
      await page.locator("#sample").click();
      await save();
    }
    for (let revision = 1; revision < plan.revisions; revision++) await save();
    await page.reload();
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-resume").click();
    const documents = page.locator("#draft-documents"), revisions = page.locator("#draft-revisions");
    const options = async (list: Locator) => list.locator("option").evaluateAll(rows => rows.map(row => ({ id: (row as HTMLOptionElement).value, label: row.textContent ?? "" })));
    const waitSize = (id: string, count: number) => page.waitForFunction(({ id, count }) => (document.getElementById(id) as HTMLSelectElement)?.options.length === count, { id, count });
    await waitSize("draft-documents", plan.pageSize);
    const newest = await options(documents);
    expect(new Set(newest.map(row => row.id)).size).toBe(plan.pageSize);
    expect(newest.every(row => row.label.startsWith(plan.filename))).toBe(true);
    await page.locator("#draft-documents-next").click();
    await waitSize("draft-documents", 1);
    const older = await options(documents);
    expect(newest.some(row => row.id === older[0]!.id)).toBe(false);
    expect(await page.locator("#draft-documents-next").isDisabled()).toBe(true);
    await page.locator("#draft-documents-previous").click();
    await waitSize("draft-documents", plan.pageSize);
    expect(await options(documents)).toEqual(newest);
    await documents.selectOption(newest[0]!.id);
    await waitSize("draft-revisions", plan.pageSize);
    const heads = await options(revisions);
    expect(heads.map(row => Number(row.id))).toEqual(Array.from({ length: plan.pageSize }, (_, index) => plan.revisions - index));
    await page.locator("#draft-revisions-next").click();
    await waitSize("draft-revisions", 1);
    expect((await options(revisions))[0]!.id).toBe("1");
    expect(await page.locator("#draft-revisions-next").isDisabled()).toBe(true);
    await page.locator("#draft-revisions-previous").click();
    await waitSize("draft-revisions", plan.pageSize);
    expect(await options(revisions)).toEqual(heads);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 35_000);
