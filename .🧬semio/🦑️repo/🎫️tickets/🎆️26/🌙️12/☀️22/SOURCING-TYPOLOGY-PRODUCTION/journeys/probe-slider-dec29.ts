import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";
import { showModules } from "./table.ts";

/** 🎚️ A length slider drag sampled while it is held and after release, then a geometry job stopped with its Cancel control. */

const SLAB = "wood-slabs-clt-160-5s";
const browser = await chromium.launch();
for (const language of ["en", "de"] as const) {
  const editor = await open(browser, language);
  const { page, settle } = editor;
  const started = Date.now();
  const log = (...parts: unknown[]) => console.log(language, ((Date.now() - started) / 1000).toFixed(1), ...parts);
  const faults: string[] = [];
  page.on("console", message => { if (message.type() === "error" || message.type() === "warning") faults.push(message.text().slice(0, 300)); });
  const state = async () => ({ field: await editor.value("sourcing-field-length"), readout: await editor.readout("sourcing-field-length"), row: (await editor.row(SLAB).locator("td").nth(4).innerText()).replace(/\s+/gu, " ") });
  if (process.env.BEFORE === "1") {
    await showModules(page);
    await editor.select(SLAB);
    log("sections", JSON.stringify(await editor.sections()));
    const search = editor.pool().getByRole("textbox").first();
    await search.click();
    await search.pressSequentially("ipe");
    await settle(800);
    await search.fill("");
    await settle(800);
  }
  await editor.select(SLAB);
  await editor.reveal("sourcing-field-length-slider");
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!;
  const track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  log("before", JSON.stringify(await state()));
  const y = thumb.y + thumb.height / 2;
  await page.mouse.move(thumb.x + thumb.width / 2, y);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * 0.8, y, { steps: 12 });
  for (let second = 0; second < 4; second++) { await settle(2000); log("held", JSON.stringify(await state())); }
  await page.mouse.up();
  for (let second = 0; second < 3; second++) { await settle(3000); log("released", JSON.stringify(await state())); }
  await page.screenshot({ path: `${process.env.JOURNEY_ARTIFACTS}/slider-${language}.png` });
  const input = await editor.control("sourcing-field-length");
  await input.fill("18");
  await input.press("Enter");
  const cancel = editor.preview().locator('[id*="framework.operation."][id$=".cancel"]').first();
  const offered = await cancel.waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
  log("cancel offered", offered);
  if (offered) {
    await cancel.click();
    for (let turn = 0; turn < 5; turn++) {
      await settle(2000);
      log("after cancel", JSON.stringify((await editor.preview().innerText()).replace(/\s+/gu, " ").slice(0, 200)));
    }
    await page.screenshot({ path: `${process.env.JOURNEY_ARTIFACTS}/cancel-${language}.png` });
  }
  log("faults", JSON.stringify(faults.filter(line => !/preload|404/u.test(line)).slice(-6)));
  await editor.context.close();
}
await browser.close();
