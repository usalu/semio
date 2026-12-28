/** 🖼️ Renders the social preview and the manifest icons from the product favicon; run once when the mark changes. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [favicon] = process.argv.slice(2);
if (!favicon) throw Error("usage: make-images.mjs <favicon.svg>");
const here = fileURLToPath(new URL(".", import.meta.url)), out = resolve(here, "assets");
const repository = resolve(here, "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
const mark = `data:image/svg+xml;base64,${readFileSync(favicon).toString("base64")}`;
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  const render = async (width, height, body, name) => {
    await page.setViewportSize({ width, height });
    await page.setContent(`<!doctype html><style>html,body{margin:0;width:${width}px;height:${height}px;background:#001117;color:#f7f3e3;font-family:system-ui,sans-serif}</style>${body}`);
    await page.locator("img").evaluate(image => image.decode());
    await page.screenshot({ path: resolve(out, name) });
  };
  await render(1200, 630, `<div style="display:flex;align-items:center;gap:56px;height:100%;padding:0 80px"><img alt="" src="${mark}" width="320" height="320"><div><div style="font-size:88px;font-weight:700">semio · draw</div><p style="font-size:34px;margin:24px 0 8px">Vector drawing in the browser.</p><p lang="de" style="font-size:34px;margin:0">Vektorzeichnen im Browser.</p></div></div>`, "social.png");
  for (const size of [192, 512]) await render(size, size, `<img alt="" src="${mark}" width="${size}" height="${size}" style="display:block">`, `icon-${size}.png`);
} finally {
  await browser.close();
}
