/** 📄️ Exercises real slab opening pagination with an ambiguous relationship excluded. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import plan from "./ifc-slab-opening-browser.json";
import vector from "./ifc-slab-opening-pagination-cases.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("slab opening pagination excludes ambiguous relationships and preserves source", async () => {
  const original = await readFile(plan.fixture, "utf8");
  const guid = (id: number) => "0" + String(id).padStart(21, "0");
  const rows: string[] = [];
  for (let index = 0; index < vector.syntheticCount; index++) {
    const opening = vector.firstSyntheticOpening + index, relation = vector.firstSyntheticRelation + index;
    rows.push("#" + opening + "=IFCOPENINGELEMENT('" + guid(opening) + "',#56,'Synthetic',$,$,#327,#324,$,$);");
    rows.push("#" + relation + "=IFCRELVOIDSELEMENT('" + guid(relation) + "',$,$,$,#" + vector.host + ",#" + opening + ");");
  }
  rows.push("#" + vector.duplicateRelation + "=IFCRELVOIDSELEMENT('" + guid(vector.duplicateRelation) + "',$,$,$,#" + vector.host + ",#" + vector.ambiguousOpening + ");");
  const tail = original.lastIndexOf("ENDSEC;");
  expect(tail).toBeGreaterThan(0);
  expect(original.slice(tail)).toMatch(/^ENDSEC;\s+END-ISO-10303-21;/);
  const newline = original.includes("\r\n") ? "\r\n" : "\n";
  const source = Buffer.from(original.slice(0, tail) + rows.join(newline) + newline + original.slice(tail));
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(12_000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const file = page.locator("#file");
    await file.waitFor({ state: "visible" });
    await file.setInputFiles({ name: "slab-many.ifc", mimeType: "application/x-ifc", buffer: source });
    await page.locator("#entity").selectOption(vector.host);
    const search = page.locator("#entity-search"), query = "#" + vector.host;
    await search.fill(query);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
    const nav = page.locator("#slab-opening-navigation"), list = nav.locator("[data-slab-opening-select]");
    const status = nav.locator("#slab-opening-navigation-page"), heading = nav.locator("#slab-opening-navigation-title");
    const next = nav.locator("#slab-opening-navigation-next"), previous = nav.locator("#slab-opening-navigation-previous");
    const row = (id: string) => nav.locator('[data-slab-opening-select="' + id + '"]');
    await nav.waitFor({ state: "visible" });
    expect(await list.count()).toBe(vector.pageSize);
    expect(await status.textContent()).toBe("1–" + vector.pageSize + " / " + vector.totalVisible);
    expect(await row(vector.ambiguousOpening).count()).toBe(0);
    expect(await row(vector.existingOpening).count()).toBe(1);
    await next.focus();
    await next.press("Enter");
    expect(await list.count()).toBe(vector.lastPageVisible);
    expect(await status.textContent()).toBe((vector.pageSize + 1) + "–" + vector.totalVisible + " / " + vector.totalVisible);
    expect(await next.isDisabled()).toBe(true);
    expect(await heading.evaluate(node => document.activeElement === node)).toBe(true);
    expect(await row(vector.ambiguousOpening).count()).toBe(0);
    await previous.focus();
    await previous.press("Enter");
    expect(await list.count()).toBe(vector.pageSize);
    expect(await previous.isDisabled()).toBe(true);
    expect(await heading.evaluate(node => document.activeElement === node)).toBe(true);
    expect(await search.inputValue()).toBe(query);
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
