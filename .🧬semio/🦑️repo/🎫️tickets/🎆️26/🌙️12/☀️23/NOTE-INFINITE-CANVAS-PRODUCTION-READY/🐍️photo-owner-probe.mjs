import sharp from "sharp";
import { blocks, journey, newDocument, scene, spot, utility } from "./🐍️journey-lib.mjs";

await journey("photo-owner-probe", async (page, { check }) => {
  const image = await sharp({ create: { width: 200, height: 100, channels: 3, background: "#3070c0" } }).webp().toBuffer();
  const before = (await scene(page)).document.id;
  await utility(page, "Image", "Bild");
  const chooser = page.waitForEvent("filechooser");
  const at = await spot(page, 0.4, 0.4);
  await page.mouse.click(at.x, at.y);
  const pending = await chooser;
  await newDocument(page);
  let after;
  for (let i = 0; i < 120; i++) {
    after = (await scene(page))?.document?.id;
    if (after && after !== before) break;
    await page.waitForTimeout(250);
  }
  check("a new document is active before the picker returns", !!after && after !== before, { before, after });
  await pending.setFiles({ name: "delayed.webp", mimeType: "image/webp", buffer: image });
  await page.waitForTimeout(5000);
  check("the old picker does not insert into the replacement", !(await blocks(page)).some((block) => block.kind === "image"));
});
