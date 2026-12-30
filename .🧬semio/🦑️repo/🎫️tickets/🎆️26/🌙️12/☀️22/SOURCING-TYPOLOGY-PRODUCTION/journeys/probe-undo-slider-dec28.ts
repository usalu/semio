import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";

/** ↩️ What one length slider drag writes into the history, and what each Ctrl+Z after it takes back. */

const SLAB = "wood-slabs-clt-160-5s";
const browser = await chromium.launch();
const editor = await open(browser, "en");
const { page, settle } = editor;
const started = Date.now();
const log = (...parts: unknown[]) => console.log(((Date.now() - started) / 1000).toFixed(1), ...parts);
const faults: string[] = [];
page.on("console", message => { if (message.type() === "error" || message.type() === "warning") faults.push(message.text().slice(0, 300)); });
const state = async () => ({ length: await editor.value("sourcing-field-length"), row: await editor.row(SLAB).locator("td").nth(5).innerText().then(text => text.replace(/\s+/gu, " ")) });
const history = async () => {
  if (!(await page.locator("[id='panel:framework.panel.history/framework.history.actions']").isVisible().catch(() => false))) await page.locator("[id='framework.panel.history']").click();
  await settle(1500);
  return page.evaluate(() => [...document.querySelectorAll("[id^='panel:framework.panel.history/'][role=treeitem]")].map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim()).filter(Boolean));
};
for (const round of [1, 2]) {
  await editor.select(SLAB);
  await editor.reveal("sourcing-field-length-slider");
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!;
  const track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  log("round", round, "before", await state());
  const y = thumb.y + thumb.height / 2;
  const share = (thumb.x + thumb.width / 2 - track.x) / track.width;
  await page.mouse.move(thumb.x + thumb.width / 2, y);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * (share > 0.5 ? 0.2 : 0.8), y, { steps: 12 });
  await settle(round === 1 ? 4000 : 100);
  await page.mouse.up();
  await settle(5000);
  log("after drag", await state());
  log("history", JSON.stringify(await history()));
  await page.screenshot({ path: `${import.meta.dir}/../🗑️generated/journeys/probe/undo-${round}-dragged.png` });
  for (const press of [1, 2]) {
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.keyboard.press("ControlOrMeta+z");
    for (let second = 0; second < 8; second++) { await settle(1000); }
    log("after undo", press, await state(), JSON.stringify(await history()));
  }
}
console.log(faults.filter(line => !/preload|404/u.test(line)).slice(-12));
await browser.close();
