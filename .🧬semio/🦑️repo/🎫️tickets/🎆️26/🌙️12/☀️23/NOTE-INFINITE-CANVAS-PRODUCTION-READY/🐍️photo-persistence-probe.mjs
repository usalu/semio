import sharp from "sharp";
import { blocks, clearNote, journey, persisted, spot, stored, until, utility } from "./🐍️journey-lib.mjs";

await journey("photo-persistence-probe", async (page, { check, lines }) => {
  await clearNote(page);
  await persisted(page);
  const image = await sharp({ create: { width: 200, height: 100, channels: 3, background: "#3070c0" } }).webp().toBuffer();
  const ids = [];
  for (let i = 0; i < 3; i++) {
    const before = await stored(page);
    await utility(page, "Image", "Bild");
    const chooser = page.waitForEvent("filechooser");
    const at = await spot(page, 0.2 + i * 0.3, 0.4);
    await page.mouse.click(at.x, at.y);
    await (await chooser).setFiles({ name: `photo-${i}.webp`, mimeType: "image/webp", buffer: image });
    if (process.env.SEMIO_PHOTO_WAIT !== "1") await utility(page, "Direct", "Direkt");
    const all = await until(page, (items) => items.length > i, 30000);
    if (process.env.SEMIO_PHOTO_WAIT === "1") await utility(page, "Direct", "Direkt");
    ids.push(all.at(-1)?.id);
    const saved = await persisted(page, before.digest, 30000);
    const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
    console.log("STEP", i, all.map((block) => block.id), before.digest === saved.digest ? "unchanged" : "stored", notices);
    check(`image ${i + 1} reaches the projected document`, all.length === i + 1, all.map((b) => b.id));
  }
  await page.reload({ waitUntil: "domcontentloaded" });
  const { ready } = await import("./🐍️journey-lib.mjs");
  await ready(page);
  const all = await until(page, (items) => items.length === 3, 90000);
  check("all image-tool imports survive reload", all.length === 3 && ids.every((id) => all.some((block) => block.id === id)), { before: ids, after: all.map((b) => b.id) });
  check("no image or utility action was refused", !lines.some((line) => /input #\d+ (inkApplyEvents|setActiveUtility) refused/u.test(line)), lines.filter((line) => /refused/u.test(line)));
});
