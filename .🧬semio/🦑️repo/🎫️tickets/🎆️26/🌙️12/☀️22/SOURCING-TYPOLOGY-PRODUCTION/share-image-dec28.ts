/** 🖼️ Takes the picture a shared link shows: the app with a few curated parts, 1200 x 630. usage: SOURCING_URL=… bun share-image-dec28.ts <out.png> */
import { chromium, boot } from "./probe-kit-dec26.ts";
import { launch } from "./probe-kit-dec26.ts";
const browser = await chromium.launch();
const { page } = await launch({ locale: "en-GB", width: 1500, height: 788 }, browser);
await boot(page);
await page.keyboard.press("Escape");
const row = (name: string) => page.getByRole("row").filter({ hasText: name }).first();
for (const name of ["Glulam GL24h 100", "Warren girder", "Reclaimed oak pole", "IPE 200", "Double tee 400"]) {
  await row(name).scrollIntoViewIfNeeded();
  await row(name).getByRole("button", { name: /increase|add|\+/iu }).first().click();
  await page.waitForTimeout(500);
}
await row("Glulam GL24h 100").scrollIntoViewIfNeeded();
await row("Warren girder").getByText("Warren girder").click();
await page.waitForTimeout(9000);
await page.mouse.move(1490, 780);
await page.screenshot({ path: "/Users/ueli/t/s26-work/share-raw.png" });
await browser.close();
