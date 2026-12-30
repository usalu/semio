import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";
import { showModules } from "./table.ts";

/** ↩️ Ctrl+Z pressed a given time after a length slider drag shows its committed value: at once, after 2 s and after 8 s. */

const SLAB = "wood-slabs-clt-160-5s";
const browser = await chromium.launch();
for (const wait of [0, 0, 0, 0, 0, 0, 0, 0]) {
  const editor = await open(browser, "de");
  const { page, settle, eventually } = editor;
  const log = (...parts: unknown[]) => console.log("wait", wait, ...parts);
  const faults: string[] = [];
  page.on("console", message => { if ((message.type() === "error" || message.type() === "warning") && !/preload|404/u.test(message.text())) faults.push(message.text().slice(0, 300)); });
  await editor.select(SLAB);
  await settle(3000);
  await showModules(page);
  await editor.sections();
  const search = editor.pool().getByRole("textbox").first();
  await search.click();
  await search.pressSequentially("ipe");
  await settle(800);
  await search.fill("");
  await settle(800);
  await editor.select(SLAB);
  await editor.section("Geometrie 1/2");
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!;
  const track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  const before = await editor.dimensions(SLAB);
  const y = thumb.y + thumb.height / 2;
  await page.mouse.move(thumb.x + thumb.width / 2, y);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * 0.8, y, { steps: 12 });
  await eventually(async () => { if (await editor.dimensions(SLAB) === before) throw new Error("no preview"); }, 30_000).catch(error => log(String(error).slice(0, 80)));
  await page.mouse.up();
  await eventually(async () => { if (await editor.readout("sourcing-field-length") !== await editor.value("sourcing-field-length")) throw new Error("unsettled"); }, 30_000);
  await settle(wait);
  log("after drag", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("ControlOrMeta+z");
  for (let turn = 0; turn < 4; turn++) {
    await settle(4000);
    log("after undo", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  }
  await page.locator("[id='framework.panel.history']").click();
  await settle(1500);
  log("history", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id^='panel:framework.panel.history/'][role=treeitem]")].map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim()).filter(Boolean))));
  log("with History open", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  if (await editor.value("sourcing-field-length") !== "6") {
    await editor.select("wood-slabs-box-254");
    await editor.select(SLAB);
    await settle(3000);
    log("REPAINTED by another selection", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  }
  log("faults", JSON.stringify(faults.slice(-6)));
  await editor.context.close();
}
await browser.close();
