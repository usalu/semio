import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
/** 🕳️ Exercises top-recess authoring from the actual browser and exports its IFC. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Browser } from "playwright";
import plan from "./ifc-slab-cut-browser.json";
const candidate=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite }=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("bilingual keyboard mode, requested depth, export and history",async()=>{
  const {server,origin}=await serveStaticSite(candidate);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true}); page.setDefaultTimeout(7500);
    const save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
    await page.goto(origin); await page.locator("#language").selectOption("en"); await page.locator("#new-edition").selectOption(plan.edition); await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click(); await page.locator("#prism-kind").selectOption("slab");
    for(const [field,value] of Object.entries(plan.slab)) await page.locator("#wall-"+field).fill(String(value));
    await page.locator("#wall-create").click(); const before=await save();
    const reopenedName = "reopened-slab.ifc";
    await page.locator("#file").setInputFiles({ name: reopenedName, mimeType: "application/x-ifc", buffer: before });
    await awaitIfcBrowserOpen(page,reopenedName,true);
    await page.locator("#entity").selectOption(plan.host);
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    expect(await save()).toEqual(before);
    const form=page.locator("#slab-cut-authoring"); await form.locator("summary").click(); await form.locator("#slab-cut-mode").waitFor();
    for(const [field,value] of Object.entries(plan.opening)) await form.locator("#slab-cut-"+field).fill(String(value));
    const mode = form.getByRole("group", { name: "Cut type" });
    const recess = mode.getByRole("radio", { name: "Top recess" });
    const depth = form.getByLabel("Recess depth (m)");
    await recess.press("Space");
    expect(await recess.isChecked()).toBe(true);
    await depth.fill("0.1");
    await page.locator("#language").selectOption("de");
    expect(await form.getByLabel("Vertiefungstiefe (m)").inputValue()).toBe("0.1");
    await page.locator("#language").selectOption("en");
    await mode.getByRole("radio", { name: "Through opening" }).check(); await recess.check(); expect(await depth.inputValue()).toBe("0.1"); expect(await form.locator("#slab-cut-x").inputValue()).toBe(String(plan.opening.x));
    await depth.fill("0.2"); await form.getByRole("button",{name:"Create slab opening"}).click(); await page.locator("#status").getByText("Use a positive recess depth",{exact:false}).waitFor(); expect(await save()).toEqual(before);
    await depth.fill("0.1");
    const create = form.getByRole("button", { name: "Create slab opening" });
    await page.evaluate(() => {
      const status = document.querySelector("#status")!;
      const cancel = document.querySelector<HTMLButtonElement>("#cancel")!;
      const observer = new MutationObserver(() => {
        if (!status.textContent?.startsWith("Applying edit · ") || cancel.disabled) return;
        observer.disconnect();
        cancel.click();
      });
      observer.observe(status, { childList: true, subtree: true, characterData: true });
    });
    await create.click();
    await page.getByText("Cancelled", { exact: true }).waitFor();
    expect(await save()).toEqual(before);
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    expect(await depth.inputValue()).toBe("0.1");
    await create.click();
    const after = await save();
    expect(after).not.toEqual(before);
    await page.locator("#undo").click(); expect(await save()).toEqual(before); await page.locator("#redo").click(); expect(await save()).toEqual(after);
    const openingId=after.toString().match(/^#(\d+)=IFCOPENINGELEMENT\(/m)?.[1]; expect(openingId).toBeDefined();
    await form.locator("summary").click(); await form.locator("#slab-cut-x").fill("-1"); await form.locator("#slab-cut-y").fill("0"); await form.locator("#slab-cut-length").fill("1"); await form.locator("#slab-cut-width").fill("1");
    await form.getByRole("button",{name:"Create slab opening"}).click(); const two=await save(); expect([...two.toString().matchAll(/=IFCRELVOIDSELEMENT\(/g)]).toHaveLength(2);
    await page.getByRole("button",{name:"Inspect opening #"+openingId,exact:true}).click(); await page.getByText("Inspect slab opening",{exact:true}).click();
    const removal=page.locator("#slab-remove-form"); await removal.getByRole("checkbox",{name:"I want to remove this slab opening."}).check(); await removal.getByRole("button",{name:"Remove slab opening"}).click();
    const removed=await save(); expect([...removed.toString().matchAll(/=IFCRELVOIDSELEMENT\(/g)]).toHaveLength(1); await page.locator("#undo").click(); expect(await save()).toEqual(two); await page.locator("#redo").click(); expect(await save()).toEqual(removed);
    await page.locator("#language").selectOption("de");
    await form.locator("summary").click();
    const german = form.getByRole("group", { name: "Ausschnittart" });
    await german.waitFor();
    await german.getByRole("radio", { name: "Vertiefung von oben" }).press("Space");
    expect(await form.getByLabel("Vertiefungstiefe (m)").isEnabled()).toBe(true);
    const captures = process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated");
    await writeFile(join(captures, "ifc-slab-recess-browser.ifc"), after);
    await writeFile(join(captures, "ifc-slab-recess-browser-two.ifc"), two);
    await writeFile(join(captures, "ifc-slab-recess-browser-removed.ifc"), removed);
  } finally {
    try { await browser?.close(); }
    finally { await closeStaticSite(server); }
  }
},35000);
