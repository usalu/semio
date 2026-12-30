import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("GlobalId lookup follows structural undo and redo", async () => {
  const { server, origin } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    const page = await browser.newPage({acceptDownloads:true});
    const fixture = await readFile(process.env.IFC_BEAM_CAPTURE ?? join(import.meta.dirname,"🗑️generated/ifc-beam-authored.ifc"));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"beam.ifc",mimeType:"application/x-ifc",buffer:fixture});
    await page.locator('#entity option[value="41"]').waitFor({state:"attached"});
    await page.locator("#entity").selectOption("41");
    await page.getByText("Duplicate beam",{exact:true}).first().click();
    await page.locator("#duplicate-wall-x").fill("1");
    await page.locator("#duplicate-wall-y").fill("2");
    await page.getByRole("button",{name:"Duplicate beam",exact:true}).click();
    const [download] = await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    const copied = (await readFile((await download.path())!)).toString();
    const beams = [...copied.matchAll(/^#(\d+)=\s*IFCBEAM\('([^']+)'/gm)];
    expect(beams).toHaveLength(2);
    const row = beams.find(match => match[1] !== "41")!, id = row[1]!, guid = row[2]!;
    await page.locator("#entity-search").fill(guid);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
    await page.locator("#entity").selectOption(id);
    await page.locator("#undo").click();
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent === "No matching entities");
    await page.locator("#redo").click();
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
    expect(await page.locator('#entity option[value="' + id + '"]').count()).toBe(1);
  } finally { await browser.close(); await closeStaticSite(server); }
}, 35000);
