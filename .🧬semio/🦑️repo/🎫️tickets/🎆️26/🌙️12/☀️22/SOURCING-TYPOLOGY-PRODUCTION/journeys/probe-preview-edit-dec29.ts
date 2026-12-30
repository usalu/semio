/** 🧯️ A slider preview held until the guest is idle, then another row's count changed by keyboard with the pointer still down. usage: SOURCING_URL=… bun probe-preview-edit-dec29.ts */
import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";
import { showModules } from "./table.ts";

const SLAB = "wood-slabs-clt-160-5s", OTHER = process.env.OTHER ?? "wood-slabs-box-254";
const browser = await chromium.launch();
for (let round = 0; round < Number(process.env.ROUNDS ?? "3"); round += 1) {
  const editor = await open(browser, "en");
  const { page, settle } = editor;
  const faults: string[] = [];
  page.on("console", message => { if (message.type() === "error" && !/preload|404/u.test(message.text())) faults.push(message.text().slice(0, 300)); });
  await editor.select(SLAB);
  await settle(3000);
  await showModules(page);
  const titles = await editor.sections();
  await editor.section(titles.find(title => title.startsWith("Geometry"))!);
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!, track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  const y = thumb.y + thumb.height / 2;
  await page.mouse.move(thumb.x + thumb.width / 2, y);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * 0.8, y, { steps: 12 });
  await settle(8000);
  const count = editor.row(OTHER).getByRole("spinbutton").first();
  await count.press("ArrowUp");
  await settle(6000);
  await page.mouse.move(track.x + track.width * 0.6, y, { steps: 4 });
  await settle(2000);
  await page.mouse.up();
  await settle(6000);
  console.log("round", round, "stepper", await editor.row(OTHER).getByRole("spinbutton").first().inputValue().catch(() => "?"), "faults", JSON.stringify(faults.slice(0, 6)));
  await editor.context.close();
}
await browser.close();
