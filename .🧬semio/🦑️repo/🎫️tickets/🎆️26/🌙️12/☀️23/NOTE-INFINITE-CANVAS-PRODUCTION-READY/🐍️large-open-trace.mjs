import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { blocks, clearNote, deliver, journey, openFile, spot } from "./🐍️journey-lib.mjs";

await journey("large-open-trace", async (page, { out, check }) => {
  const png = await sharp(randomBytes(450 * 450 * 3), { raw: { width: 450, height: 450, channels: 3 } }).png().toBuffer();
  const file = join(out, "large.png");
  writeFileSync(file, png);
  await clearNote(page);
  await deliver(page, "drop", { files: [{ name: "large.png", type: "image/png", base64: png.toString("base64") }] }, await spot(page, 0.5, 0.5));
  for (let i = 0; i < 12; i++) {
    await page.waitForTimeout(5000);
    const all = await blocks(page);
    const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
    console.log("DROP", (i + 1) * 5, all.map((b) => b.kind), notices);
    if (all.some((b) => b.kind === "image") || notices.length) break;
  }
  await clearNote(page);
  await openFile(page, file);
  for (let i = 0; i < 18; i++) {
    await page.waitForTimeout(5000);
    const all = await blocks(page).catch(() => []);
    const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
    const progress = await page.locator("progress, [data-semio-command-stall], [role=progressbar]").allTextContents();
    console.log("OPEN", (i + 1) * 5, all.map((b) => b.kind), notices, progress);
    if (all.length || notices.length) break;
  }
  check("trace completed", true);
});
